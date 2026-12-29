<?php
declare(strict_types=1);

function pass(array &$times, array $off, string $a, string $b, int $minutes): bool
{
    if (!isset($times[$a]) || in_array($a, $off, true)) return false;
    $at = $times[$a] + $minutes;
    if (isset($times[$b]) && $times[$b] <= $at) return false;
    $times[$b] = $at;
    return true;
}

function solve(array $x): array
{
    ['links' => $links, 'start' => $start] = $x;
    $off = array_diff($x['off'], [$start]);
    $times = [$start => 0];
    do {
        $changed = false;
        foreach ($links as [$a, $b, $minutes]) {
            if (pass($times, $off, $a, $b, $minutes)) $changed = true;
            if (pass($times, $off, $b, $a, $minutes)) $changed = true;
        }
    } while ($changed);
    $missed = [];
    foreach ($links as [$a, $b]) {
        if (!isset($times[$a]) && !in_array($a, $missed, true)) $missed[] = $a;
        if (!isset($times[$b]) && !in_array($b, $missed, true)) $missed[] = $b;
    }
    $reached = [];
    foreach ($times as $name => $at) $reached[] = [$name, $at];
    usort($reached, fn(array $p, array $q) => $p[1] <=> $q[1] ?: strcmp($p[0], $q[0]));
    sort($missed, SORT_STRING);
    return ['times' => $reached, 'missed' => $missed];
}
