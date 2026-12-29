defmodule Prog do
  def solve(%{"reserve" => reserve, "bids" => bids}) do
    bids = Enum.with_index(bids)
    last = Map.new(bids, fn {[who, _], i} -> {who, i} end)
    pick(bids, last, reserve, nil, 0, reserve)
  end

  defp pick([], _last, _reserve, nil, _best, _second), do: nil
  defp pick([], _last, _reserve, winner, _best, second), do: %{"winner" => winner, "pays" => second}

  defp pick([{[who, amount], i} | bids], last, reserve, winner, best, second) do
    cond do
      amount < reserve or :erlang.map_get(who, last) != i -> pick(bids, last, reserve, winner, best, second)
      winner == nil -> pick(bids, last, reserve, who, amount, second)
      amount > best -> pick(bids, last, reserve, who, amount, best)
      true -> pick(bids, last, reserve, winner, best, max(second, amount))
    end
  end
end
