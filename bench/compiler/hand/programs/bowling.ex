defmodule Prog do
  def solve(balls), do: go(balls, 10, 0)

  defp go(_balls, 0, _total), do: []
  defp go([10 | [b, c | _] = rest], left, total), do: add(rest, left, total + 10 + b + c)
  defp go([10 | _], _left, _total), do: []
  defp go([a, b, c | rest], left, total) when a + b == 10, do: add([c | rest], left, total + 10 + c)
  defp go([a, b], _left, _total) when a + b == 10, do: []
  defp go([a, b | rest], left, total), do: add(rest, left, total + a + b)
  defp go(_balls, _left, _total), do: []

  defp add(rest, left, total), do: [total | go(rest, left - 1, total)]
end
