<?php
declare(strict_types=1);

function solve(array $x): array
{
    $cards = $x['cards'];
    foreach ($x['do'] as $step) {
        $words = explode(' ', $step);
        $size = count($cards);
        switch ($words[0]) {
            case 'cut':
                $n = (int) $words[1];
                $cards = [...array_slice($cards, $n), ...array_slice($cards, 0, $n)];
                break;
            case 'deal':
                $n = (int) $words[1];
                $out = [];
                for ($pile = 0; $pile < $n && $pile < $size; $pile++) {
                    for ($i = $pile + intdiv($size - 1 - $pile, $n) * $n; $i >= 0; $i -= $n) $out[] = $cards[$i];
                }
                $cards = $out;
                break;
            case 'flip':
                $cards = array_reverse($cards);
                break;
            case 'burn':
                array_shift($cards);
                break;
            default:
                $half = intdiv($size + 1, 2);
                $out = [];
                for ($i = 0; $i < $half; $i++) {
                    $out[] = $cards[$i];
                    if ($half + $i < $size) $out[] = $cards[$half + $i];
                }
                $cards = $out;
        }
    }
    return $cards;
}
