defmodule Prog do
  def solve(%{"places" => places, "events" => events}), do: go(events, places, [], 0, 0, 0)

  defp go([], _places, inside, _size, earned, refused) do
    cars = inside |> Enum.map(fn {car, _} -> car end) |> Enum.reverse()
    %{"earned" => earned, "refused" => refused, "inside" => cars}
  end

  defp go([[at, what, car] | events], places, inside, size, earned, refused) do
    case {what, List.keyfind(inside, car, 0)} do
      {"in", nil} when size < places ->
        go(events, places, [{car, at} | inside], size + 1, earned, refused)

      {"in", _} ->
        go(events, places, inside, size, earned, refused + 1)

      {_, nil} ->
        go(events, places, inside, size, earned, refused)

      {_, {_, since}} ->
        go(events, places, List.keydelete(inside, car, 0), size - 1, earned + fee(at - since), refused)
    end
  end

  defp fee(stay) when stay > 15, do: min(12, 2 * div(stay + 59, 60))
  defp fee(_stay), do: 0
end
