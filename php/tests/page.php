<?php
declare(strict_types=1);
require __DIR__ . '/bootstrap.php';

$page = file_get_contents(__DIR__ . '/../README.md');
if (str_contains($page, '<!-- package: in preparation -->')) throw new RuntimeException('Placeholder page');
foreach (RiceMath\FiniteFieldsCodes\FiniteFieldsCodes::functions() as $full) {
    $name = substr($full, strlen('rm_finitefieldscodes_'));
    if (!str_contains($page, '| `' . $name . '(')) {
        throw new RuntimeException('Missing function table row: ' . $name);
    }
}
preg_match('/```php\n(.*?)```/s', $page, $source);
preg_match('/Output:\s*```text\n(.*?)```/s', $page, $output);
if (!isset($source[1], $output[1])) throw new RuntimeException('Missing complete example or output');
$path = dirname(__DIR__, 2) . '/target/php/example.php';
file_put_contents($path, $source[1]);
ob_start();
require $path;
$actual = ob_get_clean();
same($actual, $output[1], 'page example output');
echo "PHP page: complete example ran and output matches\n";
