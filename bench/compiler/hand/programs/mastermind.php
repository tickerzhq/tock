<?php
declare(strict_types=1);

function fits(array $letters, string $secret, string $guess, int $black, int $white): bool
{
    $exact = 0;
    for ($i = 0; $i < 3; $i++) if ($guess[$i] === $secret[$i]) $exact++;
    if ($exact !== $black) return false;
    $shared = 0;
    foreach ($letters as $c) $shared += min(substr_count($guess, $c), substr_count($secret, $c));
    return $shared - $exact === $white;
}

function solve(array $x): array
{
    $letters = str_split($x['colors']);
    sort($letters);
    $left = 0;
    $first = null;
    foreach ($letters as $a) {
        foreach ($letters as $b) {
            foreach ($letters as $c) {
                $secret = $a . $b . $c;
                foreach ($x['guesses'] as [$guess, $black, $white]) {
                    if (!fits($letters, $secret, $guess, $black, $white)) continue 2;
                }
                $left++;
                $first ??= $secret;
            }
        }
    }
    return ['left' => $left, 'first' => $first];
}
