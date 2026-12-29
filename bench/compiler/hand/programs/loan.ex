defmodule Prog do
  def solve(%{"debt" => debt, "percent" => percent, "pay" => pay, "extra" => extra}) do
    extra = Map.new(extra, fn {year, amount} -> {String.to_integer(year), amount} end)
    last_extra = extra |> Map.keys() |> Enum.max(fn -> 0 end)
    go(debt, 0, 0, 0, percent, pay, extra, last_extra)
  end

  defp go(debt, years, interest, last, _percent, _pay, _extra, _last_extra) when debt <= 0,
    do: %{"years" => years, "interest" => interest, "last" => last}

  defp go(debt, years, interest, _last, percent, pay, extra, last_extra) do
    years = years + 1
    added = div(debt * percent * 2 + 100, 200)
    last = min(debt + added, pay + Map.get(extra, years, 0))
    left = debt + added - last

    if left >= debt and last_extra <= years,
      do: nil,
      else: go(left, years, interest + added, last, percent, pay, extra, last_extra)
  end
end
