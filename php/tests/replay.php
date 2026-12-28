<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodes as Codes;
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodesException;
use RiceMath\FiniteFieldsCodes\Result;

$layouts = <<<'LAYOUTS'
is_prime:n
rs_generator:field n k alpha
rs_encode:field n k alpha message...
rs_syndromes:field n k alpha word...
rs_decode:field n k alpha word...
rs_decode_erasures:field n k alpha #word word... erasures...
squarefree_factorization:field f...
distinct_degree_factorization:field f...
equal_degree_factorization:field d f...
factor:field f...
weight_distribution:field n k generator...
krawtchouk:q n j x
macwilliams:q n k a...q
poly_degree:a...
poly_add:field #a a... b...
poly_sub:field #a a... b...
poly_mul:field #a a... b...
poly_rem:field #a a... b...
poly_gcd:field #a a... b...
poly_monic:field a...
poly_derivative:field a...
poly_scale:field c a...
poly_div_rem:field #a a... b...
poly_eval:field x a...
poly_mul_mod:field #a #b a... b... m...
poly_pow_mod:field #a e:q a... m...
bch_generator:m prim t
bch_dimension:m prim t
bch_encode:m prim t message:q
bch_syndromes:m prim t word:q
qr_generators:n
cyclic_encode:n g:q message:q
bch_decode:m prim t word:q
sphere_volume:q n r
singleton_bound:q n d
hamming_bound:q n d
gilbert_varshamov_bound:q n d
plotkin_bound:n d
griesmer_length:q k d:q
hamming_encode:r message:q
hamming_syndrome:r word:q
hamming_decode:r word:q
extended_hamming_encode:r message:q
extended_hamming_decode:r word:q
is_irreducible:field f...
order_of_x:field f...
is_primitive:field f...
first_irreducible:field m
first_primitive:field m
count_irreducible:field m
count_primitive:field m
rm_dimension:r m
rm_generator:r m
rm_encode:r m message:q
rm_decode:r m word:q
rm1_decode_ml:m word:q
rm1_decode_soft:m soft...s
LAYOUTS;
$layouts = explode("\n", trim($layouts));

function bits(string $text): array
{
    if ($text === '-') return [];
    return array_map(static fn($s) => strrev(hex2bin(str_pad($s, 16, '0', STR_PAD_LEFT))),
        explode(',', $text));
}
function argumentValues(string $layout, array $slots): array
{
    $values = []; $lengths = []; $offset = 0;
    foreach (explode(' ', $layout) as $token) {
        if ($token[0] === '#') {
            $lengths[substr($token, 1)] = (int) unpack('d', $slots[$offset++])[1];
        } elseif (str_contains($token, '...')) {
            [$name, $raw] = explode('...', $token);
            $length = $lengths[$name] ?? count($slots) - $offset;
            $items = [];
            for ($i = 0; $i < $length; $i++) {
                $items[] = (int) unpack($raw === 'q' ? 'q' : 'd', $slots[$offset++])[1];
            }
            $values[$name] = $items;
        } else {
            $parts = explode(':', $token);
            $values[$parts[0]] = (int) unpack(count($parts) === 2 ? 'q' : 'd', $slots[$offset++])[1];
        }
    }
    same($offset, count($slots), 'argument slot count');
    return $values;
}
function encoded(string $name, mixed $result): array
{
    $raw = 0;
    if ($result instanceof Result) {
        $f = $result->fields;
        if (isset($f['q'])) $values = [count($f['q']), ...$f['q'], ...$f['r']];
        elseif (isset($f['found'])) $values = [$f['out'], $f['found']];
        elseif (isset($f['out_errors'])) $values = [$f['out_errors'], ...$f['out']];
        elseif (isset($f['codeword'])) { $values = [$f['codeword'], $f['message'], $f['errors']]; $raw = 2; }
        elseif (isset($f['g1'])) { $values = [$f['g1'], $f['g2']]; $raw = 2; }
        elseif (isset($f['hi'])) { $values = [$f['hi'], $f['lo']]; $raw = 2; }
        else throw new RuntimeException('Unknown record: ' . $name);
    } elseif (is_array($result)) {
        $values = [];
        foreach ($result as $v) {
            if ($v instanceof Result) $values = [...$values, $v->multiplicity, $v->len, ...$v->coeffs];
            else $values[] = $v;
        }
        if (in_array($name, ['rm_generator', 'weight_distribution', 'macwilliams'], true)) $raw = count($values);
    } else {
        $values = [$result];
        if (in_array($name, ['bch_generator', 'bch_encode', 'cyclic_encode', 'hamming_encode',
            'extended_hamming_encode', 'order_of_x', 'griesmer_length', 'count_primitive', 'rm_encode'], true)) $raw = 1;
    }
    return array_map(static fn($i) => $i < $raw ? pack('q', $values[$i]) : pack('d', (float) $values[$i]),
        array_keys($values));
}
$count = 0; $seen = []; $ended = false;
foreach (file($argv[1], FILE_IGNORE_NEW_LINES) as $line) {
    if ($ended) throw new RuntimeException('Data after END');
    if (str_starts_with($line, 'END ')) {
        same((int) substr($line, 4), $count, 'END count'); $ended = true; continue;
    }
    $cells = explode("\t", $line);
    [$name, $layout] = explode(':', $layouts[(int) $cells[1]], 2);
    $values = argumentValues($layout, bits($cells[3]));
    // Reorder layout values into the public C input order, using the declarations.
    $declarations = file_get_contents(__DIR__ . '/../src/declarations.h');
    preg_match('/rm_finitefieldscodes_' . $name . '\(([^)]*)\)/', $declarations, $match);
    $args = [];
    foreach (explode(',', $match[1]) as $param) {
        preg_match('/(\w+)\s*$/', trim($param), $p);
        if (array_key_exists($p[1], $values)) $args[] = $values[$p[1]];
    }
    $status = (int) $cells[5];
    try {
        $result = Codes::$name(...$args);
        same($status, 0, $name . ' expected error');
        same(encoded($name, $result), bits($cells[4]), $name . ' [' . $cells[2] . ']');
    } catch (FiniteFieldsCodesException $error) {
        if ($status === 0) throw $error;
        same($error->getCode(), $status, $name . ' error code');
        same($error->field, $cells[6] === '-' ? '' : $cells[6], $name . ' error field');
    }
    $seen[$name] = true; $count++;
}
same($ended, true, 'END present');
same(count($seen), count($layouts), 'replayed layouts');
foreach (Codes::functions() as $full) {
    $name = substr($full, strlen('rm_finitefieldscodes_'));
    if (!isset($seen[$name])) echo "No native transport replay: $name (separate GF2m/NTT or API test)\n";
}
echo "PHP replay: $count rows, exact bits; no float or double mathematical forms in this API\n";
