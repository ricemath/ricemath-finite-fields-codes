<?php
declare(strict_types=1);
error_reporting(E_ALL);
set_error_handler(static function(int $severity, string $message, string $file, int $line): never {
    throw new ErrorException($message, 0, $severity, $file, $line);
});
require_once __DIR__ . '/../src/FiniteFieldsCodes.php';

function same(mixed $got, mixed $want, string $context): void
{
    if ($got !== $want) throw new RuntimeException($context . ': expected ' .
        var_export($want, true) . ', got ' . var_export($got, true));
}
function numbers(string $text): array
{
    $text = trim($text, '[]');
    return $text === '' || $text === '-' ? [] : array_map('intval', explode(',', $text));
}
function failure(Closure $call, string $context): void
{
    try { $call(); } catch (RiceMath\FiniteFieldsCodes\FiniteFieldsCodesException) { return; }
    throw new RuntimeException('Expected library error: ' . $context);
}
