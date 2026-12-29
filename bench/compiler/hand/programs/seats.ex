defmodule Prog do
  def solve(%{"seats" => seats, "votes" => votes, "bar" => bar}) do
    all = votes |> Map.values() |> Enum.sum()
    parties = for {name, n} <- votes, n * 100 >= bar * all, do: {name, n, 0}

    parties
    |> Enum.sort()
    |> share(seats)
    |> Enum.filter(fn {_, _, won} -> won > 0 end)
    |> Enum.sort_by(fn {name, _, won} -> {-won, name} end)
    |> Enum.map(fn {name, _, won} -> [name, won] end)
  end

  defp share([], _left), do: []
  defp share(parties, 0), do: parties

  defp share([first | rest] = parties, left) do
    {name, _, _} = best(rest, first)
    share(give(parties, name), left - 1)
  end

  defp best([], top), do: top

  defp best([{_, n, won} = party | rest], {_, m, has} = top) do
    a = n * (has + 1)
    b = m * (won + 1)
    if a > b or (a == b and n > m), do: best(rest, party), else: best(rest, top)
  end

  defp give([{name, n, won} | rest], name), do: [{name, n, won + 1} | rest]
  defp give([party | rest], name), do: [party | give(rest, name)]
end
