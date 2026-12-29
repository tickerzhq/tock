defmodule Prog do
  def solve(%{"cards" => cards, "do" => steps}), do: Enum.reduce(steps, cards, &step/2)

  defp step("cut " <> n, cards) do
    n = String.to_integer(n)
    {top, rest} = Enum.split(cards, n)
    rest ++ top
  end

  defp step("deal " <> n, cards), do: cards |> deal(String.to_integer(n)) |> Enum.concat()
  defp step("flip", cards), do: Enum.reverse(cards)
  defp step("burn", cards), do: Enum.drop(cards, 1)

  defp step(_mix, cards) do
    {top, rest} = Enum.split(cards, div(length(cards) + 1, 2))
    weave(top, rest)
  end

  defp deal(cards, n), do: round(cards, List.duplicate([], n), [])

  defp round([], piles, done), do: Enum.reverse(done, piles)
  defp round(cards, [], done), do: round(cards, Enum.reverse(done), [])
  defp round([card | cards], [pile | piles], done), do: round(cards, piles, [[card | pile] | done])

  defp weave([a | as], bs), do: [a | weave(bs, as)]
  defp weave([], bs), do: bs
end
