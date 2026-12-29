<?php
declare(strict_types=1);

function solve(array $moves): array
{
    $stock = [];
    $head = 0;
    $held = 0;
    $profit = 0;
    $missed = 0;
    foreach ($moves as [$what, $n, $price]) {
        $left = $n;
        if ($what === 'buy') {
            $stock[] = [$n, $price];
            $held += $n;
        } elseif ($what === 'sell') {
            if ($held < $n) {
                $missed++;
                continue;
            }
            $held -= $n;
            while ($left > 0) {
                $take = min($left, $stock[$head][0]);
                $profit += $take * ($price - $stock[$head][1]);
                $stock[$head][0] -= $take;
                $left -= $take;
                if ($stock[$head][0] === 0) $head++;
            }
        } else {
            while ($left > 0 && count($stock) > $head) {
                $end = count($stock) - 1;
                $take = min($left, $stock[$end][0]);
                $profit -= $take * $stock[$end][1];
                $stock[$end][0] -= $take;
                $left -= $take;
                $held -= $take;
                if ($stock[$end][0] === 0) array_pop($stock);
            }
        }
    }
    return ['profit' => $profit, 'missed' => $missed, 'left' => array_slice($stock, $head)];
}
