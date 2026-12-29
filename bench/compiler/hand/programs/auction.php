<?php
declare(strict_types=1);

function solve(array $x): ?array
{
    $reserve = $x['reserve'];
    $bids = $x['bids'];
    $last = [];
    foreach ($bids as $i => [$who]) $last[$who] = $i;
    $winner = null;
    $best = 0;
    $second = $reserve;
    foreach ($bids as $i => [$who, $amount]) {
        if ($amount < $reserve || $last[$who] !== $i) continue;
        if ($winner === null) {
            $winner = $who;
            $best = $amount;
        } elseif ($amount > $best) {
            $second = $best;
            $winner = $who;
            $best = $amount;
        } elseif ($amount > $second) {
            $second = $amount;
        }
    }
    return $winner === null ? null : ['winner' => $winner, 'pays' => $second];
}
