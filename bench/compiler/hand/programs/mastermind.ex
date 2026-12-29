defmodule Prog do
  def solve(%{"colors" => colors, "guesses" => guesses}) do
    letters = colors |> String.to_charlist() |> Enum.sort()
    turns = for [<<a, b, c>>, black, white] <- guesses, do: {{a, b, c}, black, white}

    found =
      for a <- letters, b <- letters, c <- letters, fits_all(turns, letters, {a, b, c}), do: <<a, b, c>>

    %{"left" => length(found), "first" => List.first(found)}
  end

  defp fits_all([], _letters, _secret), do: true
  defp fits_all([turn | turns], letters, secret), do: fits(turn, letters, secret) and fits_all(turns, letters, secret)

  defp fits({{x, y, z} = guess, black, white}, letters, {a, b, c} = secret) do
    exact = one(a, x) + one(b, y) + one(c, z)
    exact == black and shared(letters, guess, secret, 0) - exact == white
  end

  defp shared([], _guess, _secret, sum), do: sum
  defp shared([l | rest], guess, secret, sum), do: shared(rest, guess, secret, sum + min(count(guess, l), count(secret, l)))

  defp count({a, b, c}, l), do: one(a, l) + one(b, l) + one(c, l)

  defp one(a, a), do: 1
  defp one(_, _), do: 0
end
