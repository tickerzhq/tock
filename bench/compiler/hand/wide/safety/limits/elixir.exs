defmodule Limits do
  def count(0, i), do: count(0, rem(i + 1, 1000))
  def count(n, _), do: IO.puts(n + 1)
end

[text] = System.argv()
Limits.count(String.to_integer(text), 0)
