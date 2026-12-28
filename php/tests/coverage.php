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
$omitted = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    if ($line === '' || str_starts_with($line, '#')) continue;
    [$name, $reason] = explode("\t", $line, 2);
    if (trim($reason) === '') throw new RuntimeException('Missing omission reason: ' . $name);
    $omitted[] = $name;
}
$missing = uncovered($header, Codes::functions(), $omitted);
if ($missing) throw new RuntimeException('No PHP call: ' . implode(', ', $missing));
$probe = 'rm_finitefieldscodes_future_batch';
if (uncovered($header . "\nint32_t $probe(void);", Codes::functions(), $omitted) !== [$probe]) {
    throw new RuntimeException('Coverage mutation did not name the missing function');
}
echo "PHP coverage: all current C functions; missing-function probe detected\n";
