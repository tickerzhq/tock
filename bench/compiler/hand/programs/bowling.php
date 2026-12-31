<?php
declare(strict_types=1);

function solve(array $balls): array
{
    $size = count($balls);
    $totals = [];
    $i = 0;
    $total = 0;
    for ($frame = 0; $frame < 10; $frame++) {
        $strike = $i < $size && $balls[$i] === 10;
        $spare = !$strike && $i + 1 < $size && $balls[$i] + $balls[$i + 1] === 10;
        $n = $strike || $spare ? 3 : 2;
        if ($i + $n > $size) break;
        for ($j = $i; $j < $i + $n; $j++) $total += $balls[$j];
        $totals[] = $total;
        $i += $strike ? 1 : 2;
    }
    return $totals;
}
