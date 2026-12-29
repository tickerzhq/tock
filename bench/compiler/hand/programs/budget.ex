defmodule Prog do
  def solve(%{"people" => people, "costs" => costs}) do
    balance = Map.new(people, &{&1, 0})

    costs
    |> Enum.reduce(balance, fn %{"by" => by, "amount" => amount, "for" => shared}, balance ->
      shared = shared || people
      n = length(shared)
      balance = Map.update!(balance, by, &(&1 + amount))
      owe(shared, div(amount, n), rem(amount, n), balance)
    end)
    |> Enum.sort()
    |> settle()
  end

  defp owe([], _each, _extra, balance), do: balance
  defp owe([name | rest], each, extra, balance) when extra > 0, do: owe(rest, each, extra - 1, Map.update!(balance, name, &(&1 - each - 1)))
  defp owe([name | rest], each, extra, balance), do: owe(rest, each, extra, Map.update!(balance, name, &(&1 - each)))

  defp settle(balances) do
    case ends(balances, nil, 0, nil, 0) do
      {payer, owes, payee, owed} when payer != nil and payee != nil ->
        cents = min(-owes, owed)

        next =
          Enum.map(balances, fn
            {^payer, _} -> {payer, owes + cents}
            {^payee, _} -> {payee, owed - cents}
            other -> other
          end)

        [[payer, payee, cents] | settle(next)]

      _ ->
        []
    end
  end

  defp ends([], payer, owes, payee, owed), do: {payer, owes, payee, owed}
  defp ends([{name, b} | rest], _payer, owes, payee, owed) when b < owes, do: ends(rest, name, b, payee, owed)
  defp ends([{name, b} | rest], payer, owes, _payee, owed) when b > owed, do: ends(rest, payer, owes, name, b)
  defp ends([_ | rest], payer, owes, payee, owed), do: ends(rest, payer, owes, payee, owed)
end
