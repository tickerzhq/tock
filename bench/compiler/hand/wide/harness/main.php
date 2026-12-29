<?php
// main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
declare(strict_types=1);
require __DIR__ . '/prog.php';

final class Reader
{
    public static array $lines;
    public static int $at = 0;
    public static string $out = '';
}
function text(): string { return Reader::$lines[Reader::$at++]; }
function num(): int { return (int) Reader::$lines[Reader::$at++]; }
function items(callable $one): array { $v = []; for ($n = num(); $n > 0; $n--) $v[] = $one(); return $v; }
function dict(callable $one): array { $m = []; for ($n = num(); $n > 0; $n--) { $k = text(); $m[$k] = $one(); } return $m; }
function put(int|string $x): void { Reader::$out .= $x . "\n"; }
//GLUE
function every(string $whole): array { Reader::$lines = explode("\n", $whole); Reader::$at = 0; return items('read_in'); }

function main(string $path, int $reps, int $warm): void
{
    $whole = file_get_contents($path);
    $raw = every($whole);
    put(count($raw));
    foreach ($raw as $x) write_out(solve($x));
    file_put_contents('rows.txt', Reader::$out);
    $ns = 0;
    for ($k = 0; $k < $reps + $warm; $k++) {
        $xs = every($whole);
        $t = hrtime(true);
        foreach ($xs as $x) solve($x);
        if ($k >= $warm) $ns += hrtime(true) - $t;
    }
    file_put_contents('ns.txt', "$ns\n");
}
main($argv[1], (int) $argv[2], (int) $argv[3]);
