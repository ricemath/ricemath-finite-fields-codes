<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodes as C;
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodesException;
use RiceMath\FiniteFieldsCodes\Kind;

same(C::error_kind(257), 1, 'kind');
same(C::error_kind_name(257), 'invalid_input', 'kind name');
if (!preg_match('/^\d+\.\d+\.\d+/', C::version())) throw new RuntimeException('version');
try { C::hamming_encode(7, 1); throw new RuntimeException('invalid input accepted'); }
catch (FiniteFieldsCodesException $error) {
    same($error->kind, Kind::InvalidInput, 'kind enum');
    same($error->field, 'r', 'field');
    same($error->reason, 'must be in 2..=6', 'reason');
    same($error->getCode(), 257, 'full code');
    same($error->parameter, 1, 'parameter');
    foreach (['set', 'expected', 'found', 'index', 'expected_value', 'found_value'] as $field) {
        if (!isset($error->$field)) throw new RuntimeException('Missing diagnostic: ' . $field);
    }
}
failure(static fn() => C::gf2m_inv(4, 0x13, 0), 'zero inverse');
failure(static fn() => C::gf2m_add(0, 0x13, 1, 1), 'invalid m');
failure(static fn() => C::gf2m_fill_tables(17, 0x13), 'large table');
failure(static fn() => C::rs2m_generator(4, 0x13, 15, 0), 'large parity');
failure(static fn() => C::rs2m_encode(4, 0x13, 15, 11, 0, [0, 0, 0]), 'short message');
failure(static fn() => C::rs2m_syndromes(4, 0x13, 11, 15, 0, array_fill(0, 11, 0)), 'k exceeds n');
failure(static fn() => C::rs2m_decode(4, 0x13, 15, 11, 0, array_fill(0, 15, 0), [99]), 'erasure range');
failure(static fn() => C::rs2m_encode_bytes(4, 0x13, 15, 11, 0, array_fill(0, 11, 0)), 'byte field');
failure(static fn() => C::gf2m_mul_tables(4, 0x13, [0, 0], [0, 0], 1, 1), 'short table');
foreach ([static fn() => C::gf2m_add(4, 0x13, 70000, 1),
    static fn() => C::is_prime(-1), static fn() => C::is_prime(1.0),
    static fn() => C::poly_degree([1 => 2])] as $call) {
    try { $call(); throw new RuntimeException('invalid PHP value accepted'); }
    catch (InvalidArgumentException) {}
}
foreach ([static fn() => C::is_prime(), static fn() => C::is_prime(2, 3)] as $call) {
    try { $call(); throw new RuntimeException('wrong argument count accepted'); }
    catch (ArgumentCountError) {}
}
try { C::unknown_batch(); throw new RuntimeException('unknown function accepted'); }
catch (BadMethodCallException) {}
$r = C::hamming_decode(3, C::hamming_encode(3, 5) ^ 4);
same($r->message, 5, 'success after failure');
try { $r->fields = []; throw new RuntimeException('mutable result'); } catch (Error) {}
echo "PHP errors: diagnostics, input ranges, arity, immutable results, recovery\n";
