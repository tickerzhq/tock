<?php
declare(strict_types=1);

function solve(array $patients): array
{
    $size = count($patients);
    $seen = array_fill(0, $size, false);
    $visits = [];
    $now = 0;
    while (count($visits) < $size) {
        $pick = -1;
        $top = 0;
        $next = -1;
        foreach ($patients as $i => [, $arrives, $urgency]) {
            if ($seen[$i]) continue;
            if ($arrives > $now) {
                if ($next < 0 || $arrives < $next) $next = $arrives;
                continue;
            }
            $level = $urgency + intdiv($now - $arrives, 10);
            if ($pick < 0 || $level > $top || ($level === $top && $arrives < $patients[$pick][1])) {
                $pick = $i;
                $top = $level;
            }
        }
        if ($pick < 0) {
            $now = $next;
            continue;
        }
        $seen[$pick] = true;
        $visits[] = [$patients[$pick][0], $now];
        $now += $patients[$pick][3];
    }
    return $visits;
}
