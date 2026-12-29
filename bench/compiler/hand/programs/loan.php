<?php
declare(strict_types=1);

function solve(array $x): ?array
{
    ['debt' => $debt, 'percent' => $percent, 'pay' => $pay, 'extra' => $extra] = $x;
    $lastExtra = $extra === [] ? 0 : max(array_keys($extra));
    $years = 0;
    $interest = 0;
    $last = 0;
    while ($debt > 0) {
        $before = $debt;
        $years++;
        $added = intdiv($debt * $percent * 2 + 100, 200);
        $interest += $added;
        $debt += $added;
        $last = min($debt, $pay + ($extra[$years] ?? 0));
        $debt -= $last;
        if ($debt >= $before && $lastExtra <= $years) return null;
    }
    return ['years' => $years, 'interest' => $interest, 'last' => $last];
}
