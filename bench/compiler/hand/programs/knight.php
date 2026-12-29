<?php
declare(strict_types=1);

const JUMPS = [[1, 2], [2, 1], [-1, 2], [-2, 1], [1, -2], [2, -1], [-1, -2], [-2, -1]];

function solve(array $x): int
{
    $rows = $x['rows'];
    [$fromR, $fromC] = $x['from'];
    [$toR, $toC] = $x['to'];
    if ($fromR === $toR && $fromC === $toC) return 0;
    $h = count($rows);
    $w = strlen($rows[0]);
    $seen = array_fill(0, $h, array_fill(0, $w, false));
    $seen[$fromR][$fromC] = true;
    $queue = [[$fromR, $fromC, 0, false]];
    for ($head = 0; $head < count($queue); $head++) {
        [$r, $c, $moves, $wait] = $queue[$head];
        if ($wait) {
            $queue[] = [$r, $c, $moves + 1, false];
            continue;
        }
        foreach (JUMPS as [$dr, $dc]) {
            $y = $r + $dr;
            $z = $c + $dc;
            if ($y < 0 || $y >= $h || $z < 0 || $z >= $w || $seen[$y][$z]) continue;
            $cell = $rows[$y][$z];
            if ($cell === '#') continue;
            if ($y === $toR && $z === $toC) return $moves + 1;
            $seen[$y][$z] = true;
            $queue[] = [$y, $z, $moves + 1, $cell === '~'];
        }
    }
    return -1;
}
