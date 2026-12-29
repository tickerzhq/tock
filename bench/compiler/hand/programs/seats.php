<?php
declare(strict_types=1);

final class Party
{
    public int $seats = 0;
    public function __construct(public readonly string $name, public readonly int $votes) {}
}

function solve(array $x): array
{
    $bar = $x['bar'] * array_sum($x['votes']);
    $parties = [];
    foreach ($x['votes'] as $name => $n) if ($n * 100 >= $bar) $parties[] = new Party($name, $n);
    if ($parties === []) return [];
    usort($parties, fn(Party $a, Party $b) => strcmp($a->name, $b->name));
    for ($i = 0; $i < $x['seats']; $i++) {
        $best = $parties[0];
        foreach ($parties as $party) {
            $a = $party->votes * ($best->seats + 1);
            $b = $best->votes * ($party->seats + 1);
            if ($a > $b || ($a === $b && $party->votes > $best->votes)) $best = $party;
        }
        $best->seats++;
    }
    $won = [];
    foreach ($parties as $party) if ($party->seats > 0) $won[] = [$party->name, $party->seats];
    usort($won, fn(array $a, array $b) => $b[1] <=> $a[1] ?: strcmp($a[0], $b[0]));
    return $won;
}
