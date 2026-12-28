<?php
declare(strict_types=1);
require __DIR__ . '/../src/FiniteFieldsCodes.php';
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodes as Codes;

// Given a C declaration without a wrapper or omission, coverage must name it and fail.
function uncovered(string $header, array $supported, array $omitted): array
{
    preg_match_all('/\b(rm_finitefieldscodes_\w+)\s*\(/', $header, $matches);
    if (!$matches[1]) {
        throw new RuntimeException('No C functions found');
    }
    return array_values(array_diff(array_unique($matches[1]), $supported, $omitted));
}
$root = dirname(__DIR__, 2);
$header = file_get_contents($root . '/capi/include/ricemath_finitefieldscodes.h');
$probe = 'rm_finitefieldscodes_future_batch';
if (in_array('--missing-function-probe', $argv, true)) {
    $header .= "\nint32_t $probe(void);";
}
$omitted = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    if ($line === '' || str_starts_with($line, '#')) continue;
    [$name, $reason] = explode("\t", $line, 2);
    if (trim($reason) === '') throw new RuntimeException('Missing omission reason: ' . $name);
    $omitted[] = $name;
}
$missing = uncovered($header, Codes::functions(), $omitted);
if ($missing) {
    fwrite(STDERR, 'No PHP call: ' . implode(', ', $missing) . "\n");
    exit(1);
}
if (uncovered($header . "\nint32_t $probe(void);", Codes::functions(), $omitted) !== [$probe]) {
    throw new RuntimeException('Coverage mutation did not name the missing function');
}
$pipes = [];
$process = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', __FILE__, '--missing-function-probe'],
    [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
if (!is_resource($process)) throw new RuntimeException('Cannot start coverage probe');
$text = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
fclose($pipes[1]); fclose($pipes[2]);
if (proc_close($process) !== 1 || !str_contains($text, $probe)) {
    throw new RuntimeException('Missing-function coverage must exit 1 and name the call');
}
echo "PHP coverage: all current C functions; missing-function probe detected\n";
