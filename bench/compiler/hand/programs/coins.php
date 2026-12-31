<?php
declare(strict_types=1);

final class Best
{
    public int $n = -1;
    public array $counts = [];
}

function search(array $coins, int $i, int $left, int $n, array &$used, Best $best): void
{
    if ($best->n >= 0 && $n >= $best->n) return;
    if ($left === 0) {
        $best->n = $n;
        $best->counts = $used;
        return;
    }
    if ($i === count($coins)) return;
    [$value, $have] = $coins[$i];
    for ($k = min($have, intdiv($left, $value)); $k >= 0; $k--) {
        $used[$i] = $k;
        search($coins, $i + 1, $left - $k * $value, $n + $k, $used, $best);
    }
}

function solve(array $x): ?array
{
    krsort($x['coins'], SORT_NUMERIC);
    $coins = [];
    foreach ($x['coins'] as $value => $have) $coins[] = [(int) $value, $have];
    $used = array_fill(0, count($coins), 0);
    $best = new Best();
    search($coins, 0, $x['pay'], 0, $used, $best);
    if ($best->n < 0) return null;
    $out = [];
    foreach ($coins as $i => [$value]) if ($best->counts[$i] > 0) $out[] = [$value, $best->counts[$i]];
    return $out;
}
