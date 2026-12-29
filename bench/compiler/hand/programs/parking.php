<?php
declare(strict_types=1);

function find(array $inside, string $car): int
{
    foreach ($inside as $i => $parked) if ($parked[0] === $car) return $i;
    return -1;
}

function solve(array $x): array
{
    $places = $x['places'];
    $inside = [];
    $earned = 0;
    $refused = 0;
    foreach ($x['events'] as [$at, $what, $car]) {
        $i = find($inside, $car);
        if ($what === 'in') {
            if ($i >= 0 || count($inside) >= $places) $refused++;
            else $inside[] = [$car, $at];
        } elseif ($i >= 0) {
            $stay = $at - $inside[$i][1];
            if ($stay > 15) $earned += min(12, 2 * intdiv($stay + 59, 60));
            array_splice($inside, $i, 1);
        }
    }
    return ['earned' => $earned, 'refused' => $refused, 'inside' => array_column($inside, 0)];
}
