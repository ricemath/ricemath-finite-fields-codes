<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodes as C;
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodesException;

$count = 0;
foreach (file(dirname(__DIR__, 2) . '/tests/data/ntt.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) continue;
    $v = explode("\t", $line);
    $name = substr($v[0], strlen('ntt::'));
    $args = [];
    foreach (explode(';', $v[2]) as $part) {
        [$key, $value] = explode('=', $part, 2); $args[$key] = $value;
    }
    try {
        $p = (int) $args['p'];
        $got = match ($name) {
            'ntt', 'intt' => C::$name($p, numbers($args['data']), (int) $args['root']),
            'convolve_mod' => C::convolve_mod($p, numbers($args['a']), numbers($args['b'])),
            default => throw new RuntimeException('Unknown function: ' . $name),
        };
        same($v[3], '-', $line);
        same('out=[' . implode(',', $got) . ']', $v[4], $line);
    } catch (FiniteFieldsCodesException $error) {
        if ($v[3] === '-') throw $error;
        same(strtolower($error->kind->name), strtolower(explode(':', $v[3])[0]), $line);
    }
    $count++;
}
if ($count === 0) throw new RuntimeException('No NTT rows');
$root = C::ntt_root(17, 4);
same(($root * $root % 17) ** 2 % 17, 1, 'root order');
if ($root * $root % 17 === 1) throw new RuntimeException('root has order two');
failure(static fn() => C::ntt_root(17, 3), 'root invalid length');
$a = [1, 2, 3, 4]; $b = [5, 6, 7, 8]; $want = [0, 0, 0, 0];
foreach ($a as $i => $x) foreach ($b as $j => $y) $want[($i + $j) % 4] += $x * $y;
same(C::convolve_cyclic_mod(17, $a, $b), array_map(static fn($v) => $v % 17, $want), 'cyclic product');
echo "PHP NTT replay: $count rows\n";
