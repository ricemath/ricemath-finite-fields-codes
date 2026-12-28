<?php
declare(strict_types=1);
namespace RiceMath\FiniteFieldsCodes;

require_once __DIR__ . '/Kind.php';
require_once __DIR__ . '/Result.php';
require_once __DIR__ . '/FiniteFieldsCodesException.php';

/** Static calls use the C function name without rm_finitefieldscodes_. */
final class FiniteFieldsCodes
{
    private static ?\FFI $ffi = null;

    private static function declarations(): array
    {
        static $calls = null;
        if ($calls !== null) return $calls;
        $calls = [];
        $text = file_get_contents(__DIR__ . '/declarations.h');
        preg_match_all('/(?:int32_t|const char \*)\s*(rm_finitefieldscodes_\w+)\(([^)]*)\);/',
            $text, $matches, PREG_SET_ORDER);
        foreach ($matches as $match) {
            $params = [];
            foreach (explode(',', $match[2]) as $param) {
                if (trim($param) === 'void') continue;
                if (!preg_match('/^\s*(const )?(\w+)\s*(\*)?\s*(\w+)\s*$/', $param, $parts)) {
                    throw new \LogicException('Unsupported C parameter: ' . $param);
                }
                $params[] = [$parts[4], $parts[2], $parts[3] !== '', $parts[1] !== ''];
            }
            $calls[$match[1]] = $params;
        }
        return $calls;
    }

    /** Return names actually accepted by the adapter, for coverage checks. */
    public static function functions(): array
    {
        return array_keys(self::declarations());
    }

    private static function library(): \FFI
    {
        if (self::$ffi !== null) return self::$ffi;
        if (PHP_INT_SIZE !== 8) {
            throw new FiniteFieldsCodesException(9, message: 'A 64-bit PHP build is required');
        }
        $file = match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_finite_fields_codes_capi.dll',
            'Darwin' => 'libricemath_finite_fields_codes_capi.dylib',
            default => 'libricemath_finite_fields_codes_capi.so',
        };
        $explicit = getenv('RICEMATH_FINITE_FIELDS_CODES_LIB');
        $candidates = array_filter([$explicit, dirname(__DIR__) . '/lib/' . $file, $file]);
        $tried = [];
        foreach ($candidates as $candidate) {
            try {
                $tried[] = $candidate;
                self::$ffi = \FFI::cdef(file_get_contents(__DIR__ . '/declarations.h'), $candidate);
                return self::$ffi;
            } catch (\Throwable $error) {
                $tried[] = $error->getMessage();
            }
        }
        throw new FiniteFieldsCodesException(9, message: 'Library load failed; tried: ' .
            implode('; ', $tried));
    }

    private static function integer(mixed $value, string $type): int
    {
        if (!is_int($value)) throw new \InvalidArgumentException('Expected an integer: ' . $type);
        $range = match ($type) {
            'uint8_t' => [0, 255], 'uint16_t' => [0, 65535],
            'uint32_t' => [0, 4294967295], 'int32_t' => [-2147483648, 2147483647],
            'size_t' => [0, PHP_INT_MAX], default => [PHP_INT_MIN, PHP_INT_MAX],
        };
        if ($value < $range[0] || $value > $range[1]) {
            throw new \InvalidArgumentException('Integer outside ' . $type . ' range');
        }
        return $value;
    }

    private static function capacity(string $name, array $values): int
    {
        if ($name === 'exp' || $name === 'log') {
            $m = $values['m'];
            return $m >= 1 && $m <= 16 ? 1 << $m : 1;
        }
        if (isset($values['n']) && str_starts_with($values['_call'], 'rs2m_')) {
            $n = $values['n'];
            return $n >= 0 && $n <= 65535 ? max(1, 8 * ($n + 1)) : 1;
        }
        if (str_starts_with($values['_call'], 'convolve') ||
            in_array($values['_call'], ['ntt', 'intt'], true)) {
            $n = max(count($values['a'] ?? []), count($values['b'] ?? []), count($values['data'] ?? []));
            return max(1, 8 * $n);
        }
        if (str_starts_with($values['_call'], 'rs2m_generator')) {
            $n = $values['parity'];
            return $n >= 0 && $n <= 65535 ? $n + 1 : 1;
        }
        return 129;
    }

    private static function copy(\FFI\CData $value): Result
    {
        $fields = [];
        $type = \FFI::typeof($value);
        foreach ($type->getStructFieldNames() as $name) {
            if ($name === 'coeffs') {
                $items = [];
                for ($i = 0; $i < $value->len; $i++) $items[] = $value->coeffs[$i];
                $fields[$name] = $items;
            } else {
                $fields[$name] = $value->$name;
            }
        }
        return new Result($fields);
    }

    /** Supply inputs in C order; omit lengths, capacities, scratch and output parameters. */
    public static function __callStatic(string $name, array $arguments): mixed
    {
        $key = 'rm_finitefieldscodes_' . $name;
        $params = self::declarations()[$key] ?? throw new \BadMethodCallException($name);
        $ffi = self::library();
        if (in_array($name, ['version', 'error_kind', 'error_kind_name'], true)) {
            if (count($arguments) !== count($params)) throw new \ArgumentCountError($name);
            $value = $ffi->$key(...$arguments);
            return $value instanceof \FFI\CData ? \FFI::string($value) : $value;
        }
        $values = ['_call' => $name];
        $offset = 0;
        foreach ($params as [$p, $type, $pointer, $const]) {
            if (($pointer && !$const) || (!$pointer && preg_match('/_(len|cap)$/', $p))) continue;
            $value = $arguments[$offset++] ?? throw new \ArgumentCountError('Missing ' . $p);
            if ($pointer) {
                if (!is_array($value) || !array_is_list($value)) {
                    throw new \InvalidArgumentException('Expected a list: ' . $p);
                }
                $values[$p] = array_map(static fn($v) => self::integer($v, $type), $value);
            } else $values[$p] = self::integer($value, $type);
        }
        if ($offset !== count($arguments)) throw new \ArgumentCountError('Extra arguments: ' . $name);
        $native = [];
        $buffers = [];
        $outputs = [];
        foreach ($params as [$p, $type, $pointer, $const]) {
            if (!$pointer) {
                if (str_ends_with($p, '_len')) {
                    $native[] = count($values[substr($p, 0, -4)]);
                } elseif (str_ends_with($p, '_cap')) {
                    $native[] = $buffers[substr($p, 0, -4)][1];
                } else $native[] = $values[$p];
                continue;
            }
            $array = $const || in_array($p . '_cap', array_column($params, 0), true);
            $capacity = $const ? max(1, count($values[$p])) : ($array ? self::capacity($p, $values) : 1);
            $buffer = $ffi->new($type . '[' . $capacity . ']');
            $buffers[$p] = [$buffer, $capacity];
            if ($const) {
                foreach ($values[$p] as $i => $v) $buffer[$i] = $v;
            } elseif ($p !== 'scratch' && $p !== 'detail') {
                $outputs[$p] = [$type, $array];
            }
            $native[] = $buffer;
        }
        $code = $ffi->$key(...$native);
        if ($code !== 0) throw new FiniteFieldsCodesException($code, $buffers['detail'][0][0]);
        $result = [];
        foreach ($outputs as $p => [$type, $array]) {
            if (str_ends_with($p, '_len')) continue;
            [$buffer, $capacity] = $buffers[$p];
            if (!$array) {
                $result[$p] = str_starts_with($type, 'Rm') ? self::copy($buffer[0]) : $buffer[0];
                continue;
            }
            $length = isset($buffers[$p . '_len']) ? $buffers[$p . '_len'][0][0] : match ($name) {
                'weight_distribution', 'macwilliams' => $values['n'] + 1,
                'bch_syndromes' => 2 * $values['t'],
                'rs_syndromes', 'rs2m_syndromes', 'rs2m_syndromes_bytes' => $values['n'] - $values['k'],
                'rs_encode', 'rs_decode', 'rs_decode_erasures', 'rs2m_encode', 'rs2m_decode',
                'rs2m_encode_bytes', 'rs2m_decode_bytes' => $values['n'],
                default => $capacity,
            };
            $items = [];
            for ($i = 0; $i < $length; $i++) {
                $items[] = str_starts_with($type, 'Rm') ? self::copy($buffer[$i]) : $buffer[$i];
            }
            $result[$p] = $items;
        }
        return count($result) === 1 ? reset($result) : new Result($result);
    }
}
