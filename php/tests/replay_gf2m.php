<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodes as C;

$count = 0;
foreach (file(dirname(__DIR__, 2) . '/tests/data/rs_gf2m.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    if ($line === '' || $line[0] === '#' || str_starts_with($line, "kind\t")) continue;
    $v = explode("\t", $line);
    [$kind, $m, $poly, $fr, $n, $k] = $v;
    [$m, $poly, $fr, $n, $k] = array_map('intval', [$m, $poly, $fr, $n, $k]);
    $a = (int) $v[6]; $b = (int) $v[7];
    switch ($kind) {
        case 'mul':
            same(C::gf2m_mul($m, $poly, $a, $b), (int) $v[8], $line);
            same(C::gf2m_add($m, $poly, $a, $b), $a ^ $b, $line);
            $t = C::gf2m_fill_tables($m, $poly);
            same(C::gf2m_mul_tables($m, $poly, $t->exp, $t->log, $a, $b), (int) $v[8], $line);
            break;
        case 'inv': same(C::gf2m_inv($m, $poly, $a), (int) $v[8], $line); break;
        case 'pow': same(C::gf2m_pow($m, $poly, $a, $b), (int) $v[8], $line); break;
        case 'gen': same(C::rs2m_generator($m, $poly, $n - $k, $fr), numbers($v[8]), $line); break;
        case 'enc':
        case 'syn':
        case 'dec':
            $name = ['enc' => 'rs2m_encode', 'syn' => 'rs2m_syndromes', 'dec' => 'rs2m_decode'][$kind];
            $args = [$m, $poly, $n, $k, $fr, numbers($v[6])];
            if ($kind === 'dec') $args[] = numbers($v[7]);
            if ($v[8] === 'FAIL') { failure(static fn() => C::$name(...$args), $line); break; }
            $got = C::$name(...$args);
            same($kind === 'dec' ? $got->out : $got, numbers($v[8]), $line);
            if ($m === 8) {
                $name .= '_bytes';
                $got = C::$name(...$args);
                same($kind === 'dec' ? $got->out : $got, numbers($v[8]), $line);
            }
            break;
        case 'prim':
            if ($v[8] === '0') failure(static fn() => C::gf2m_mul($m, $poly, 1, 1), $line);
            else same(C::gf2m_mul($m, $poly, 1, 1), 1, $line);
            break;
        default: throw new RuntimeException('Unknown kind: ' . $kind);
    }
    $count++;
}
if ($count < 1000) throw new RuntimeException('Too few GF2m rows');
echo "PHP GF2m replay: $count rows\n";
