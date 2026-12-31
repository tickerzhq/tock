<?php
declare(strict_types=1);

function solve(array $messages): array
{
    $blocks = [];
    $last = -1;
    foreach ($messages as [$at, $who, $text]) {
        $reply = null;
        if (str_starts_with($text, '@')) {
            $space = strpos($text, ' ');
            if ($space !== false && $space > 1) {
                $reply = substr($text, 1, $space - 1);
                $text = substr($text, $space + 1);
            }
        }
        if ($reply === null && $last >= 0 && $blocks[$last]['who'] === $who && $at - $blocks[$last]['to'] <= 5) {
            $blocks[$last]['to'] = $at;
            $blocks[$last]['text'] .= ' / ' . $text;
        } else {
            $blocks[] = ['who' => $who, 'from' => $at, 'to' => $at, 'text' => $text, 'reply' => $reply];
            $last++;
        }
    }
    return $blocks;
}
