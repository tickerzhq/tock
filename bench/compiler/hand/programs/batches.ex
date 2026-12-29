defmodule Prog do
  # Every lot is in a map under its number: lots head to tail - 1 are left.
  def solve(moves), do: go(moves, %{}, 0, 0, 0, 0, 0)

  defp go([], stock, head, tail, _held, profit, missed) do
    left = for i <- head..(tail - 1)//1, do: :erlang.map_get(i, stock)
    %{"profit" => profit, "missed" => missed, "left" => left}
  end

  defp go([["buy", n, price] | moves], stock, head, tail, held, profit, missed),
    do: go(moves, Map.put(stock, tail, [n, price]), head, tail + 1, held + n, profit, missed)

  defp go([["sell", n, _] | moves], stock, head, tail, held, profit, missed) when held < n,
    do: go(moves, stock, head, tail, held, profit, missed + 1)

  defp go([["sell", n, price] | moves], stock, head, tail, held, profit, missed) do
    {stock, head, profit} = sell(n, price, stock, head, profit)
    go(moves, stock, head, tail, held - n, profit, missed)
  end

  defp go([[_, n, _] | moves], stock, head, tail, held, profit, missed) do
    {stock, tail, held, profit} = spoil(n, stock, head, tail, held, profit)
    go(moves, stock, head, tail, held, profit, missed)
  end

  defp sell(0, _price, stock, head, profit), do: {stock, head, profit}

  defp sell(n, price, stock, head, profit) do
    [have, paid] = :erlang.map_get(head, stock)

    if n < have,
      do: {%{stock | head => [have - n, paid]}, head, profit + n * (price - paid)},
      else: sell(n - have, price, stock, head + 1, profit + have * (price - paid))
  end

  defp spoil(n, stock, head, tail, held, profit) when n == 0 or head == tail, do: {stock, tail, held, profit}

  defp spoil(n, stock, head, tail, held, profit) do
    [have, paid] = :erlang.map_get(tail - 1, stock)

    if n < have,
      do: {%{stock | (tail - 1) => [have - n, paid]}, tail, held - n, profit - n * paid},
      else: spoil(n - have, stock, head, tail - 1, held - have, profit - have * paid)
  end
end
