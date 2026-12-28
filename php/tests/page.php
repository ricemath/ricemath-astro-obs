<?php

declare(strict_types=1);

// Given php/README.md, when this test runs, then the example of the page runs and prints the
// output of the page, and the page names every method of the wrapper.

require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents('php/README.md');
check(!str_contains($page, 'in preparation'), 'the page still says in preparation');
preg_match('/```php\n(.*?)\n```/s', $page, $code);
preg_match('/```text\n(.*?)\n```/s', $page, $expected);
check(isset($code[1], $expected[1]), 'the page has no example or no output');
$dir = 'target/php/example';
if (!is_dir($dir . '/vendor') && !mkdir($dir . '/vendor', 0o777, true)) {
    throw new RuntimeException('cannot make ' . $dir);
}
$src = realpath('php/src');
file_put_contents($dir . '/vendor/autoload.php', '<?php spl_autoload_register(static function (string $c): void {'
    . ' $p = "RiceMath\\\\AstroObs\\\\"; if (str_starts_with($c, $p)) {'
    . ' require ' . var_export($src, true) . " . '/' . substr(\$c, strlen(\$p)) . '.php'; } });\n");
file_put_contents($dir . '/example.php', $code[1] . "\n");
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 '
    . escapeshellarg($dir . '/example.php') . ' 2>&1';
$actual = (string) shell_exec($cmd);
check(trim($actual) === trim($expected[1]), "example output differs:\n" . $actual);
$wrapper = (string) file_get_contents('php/src/AstroObs.php');
preg_match_all('/public static function (\w+)\(/', $wrapper, $m);
foreach ($m[1] as $method) {
    check(str_contains($page, '`' . $method . '`'), 'the page does not name ' . $method);
}
echo 'page: example ran, ', count($m[1]), " methods named\n";
finish('page');
