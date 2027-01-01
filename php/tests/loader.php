<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';

function child(array $command, array $env): array
{
    $pipes = [];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    if (!is_resource($process)) throw new RuntimeException('Cannot start child');
    $text = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    fclose($pipes[1]); fclose($pipes[2]);
    return [proc_close($process), $text];
}
$root = dirname(__DIR__, 2);
$base = $root . '/target/php/loader-' . bin2hex(random_bytes(8));
foreach (['src', 'lib', 'empty'] as $dir) {
    if (!is_dir($base . '/' . $dir)) mkdir($base . '/' . $dir, 0755, true);
}
foreach (glob(__DIR__ . '/../src/*') as $file) copy($file, $base . '/src/' . basename($file));
$library = getenv('RICEMATH_FINITE_FIELDS_CODES_LIB');
$source = 'require ' . var_export($base . '/src/FiniteFieldsCodes.php', true) . '; ' .
    'echo RiceMath\\FiniteFieldsCodes\\FiniteFieldsCodes::is_prime(7);';
$command = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=32767', '-r', $source];
$env = getenv();
[$status, $text] = child($command, $env);
same([$status, $text], [0, '1'], 'explicit library');
$env['RICEMATH_FINITE_FIELDS_CODES_LIB'] = '';
$env['LD_LIBRARY_PATH'] = dirname($library);
[$status, $text] = child($command, $env);
same([$status, $text], [0, '1'], 'system library search');
$env['LD_LIBRARY_PATH'] = $base . '/empty';
$env['RICEMATH_FINITE_FIELDS_CODES_LIB'] = $base . '/absent-library.so';
[$status, $text] = child($command, $env);
if ($status === 0 || !str_contains($text, 'Library load failed; tried:') ||
    !str_contains($text, $base . '/absent-library.so') || !str_contains($text, '/lib/')) {
    throw new RuntimeException('Missing attempted paths: ' . $text);
}
copy($library, $base . '/lib/' . basename($library));
[$status, $text] = child($command, $env);
same([$status, $text], [0, '1'], 'package library after absent explicit path');
$env['PATH'] = $base . '/empty';
[$status, $text] = child(['/bin/bash', $root . '/php/gate.sh'], $env);
same($status, 1, 'missing PHP gate exit');
same($text, "MISSING TOOL: php\n", 'missing PHP gate output');
same(str_contains($text, 'SKIPPED'), false, 'missing PHP gate has no skip output');
// Simulate the prerequisite failure without a different PHP installation.
file_put_contents($base . '/empty/php', "#!/bin/sh\nexit 1\n");
chmod($base . '/empty/php', 0755);
[$status, $text] = child(['/bin/bash', $root . '/php/gate.sh'], $env);
same($status, 1, 'unsupported PHP is an error');
// Keep subsequent runs deterministic without removing any file.
rename($base . '/empty/php', $base . '/rejected-php');
echo "PHP loader: explicit, package, system, diagnostics, missing and unsupported PHP\n";
