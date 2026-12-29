<?php
declare(strict_types=1);

function solve(array $x): array
{
    $people = $x['people'];
    $balance = array_fill_keys($people, 0);
    foreach ($x['costs'] as ['by' => $by, 'amount' => $amount, 'for' => $for]) {
        $shared = $for ?? $people;
        $each = intdiv($amount, count($shared));
        $extra = $amount % count($shared);
        $balance[$by] += $amount;
        foreach ($shared as $i => $name) $balance[$name] -= $i < $extra ? $each + 1 : $each;
    }
    sort($people, SORT_STRING);
    $payments = [];
    while (true) {
        $payer = null;
        $payee = null;
        $owes = 0;
        $owed = 0;
        foreach ($people as $name) {
            $b = $balance[$name];
            if ($b < $owes) {
                $payer = $name;
                $owes = $b;
            }
            if ($b > $owed) {
                $payee = $name;
                $owed = $b;
            }
        }
        if ($payer === null || $payee === null) return $payments;
        $cents = min(-$owes, $owed);
        $balance[$payer] = $owes + $cents;
        $balance[$payee] = $owed - $cents;
        $payments[] = [$payer, $payee, $cents];
    }
}
