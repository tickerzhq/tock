defmodule Prog do
  def solve(%{"coins" => coins, "pay" => pay}) do
    kinds = coins |> Enum.map(fn {value, have} -> {String.to_integer(value), have} end) |> Enum.sort(:desc)

    case search(kinds, pay, 0, [], nil) do
      nil -> nil
      {_, used} -> Enum.reverse(used)
    end
  end

  defp search(_kinds, _left, n, _used, {least, _} = best) when n >= least, do: best
  defp search(_kinds, 0, n, used, _best), do: {n, used}
  defp search([], _left, _n, _used, best), do: best
  defp search([{value, have} | rest], left, n, used, best), do: try_counts(min(have, div(left, value)), value, rest, left, n, used, best)

  defp try_counts(k, _value, _rest, _left, _n, _used, best) when k < 0, do: best

  defp try_counts(k, value, rest, left, n, used, best) do
    more = if k > 0, do: [[value, k] | used], else: used
    best = search(rest, left - k * value, n + k, more, best)
    try_counts(k - 1, value, rest, left, n, used, best)
  end
end
