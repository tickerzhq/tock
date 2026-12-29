defmodule Prog do
  def solve(%{"links" => links, "start" => start, "off" => off}) do
    times = spread(%{start => 0}, links, List.delete(off, start))
    missed = for [a, b, _] <- links, name <- [a, b], not is_map_key(times, name), uniq: true, do: name

    %{
      "times" => times |> Enum.sort_by(fn {name, at} -> {at, name} end) |> Enum.map(&Tuple.to_list/1),
      "missed" => Enum.sort(missed)
    }
  end

  defp spread(times, links, off) do
    case round(links, times, off) do
      ^times -> times
      next -> spread(next, links, off)
    end
  end

  defp round([], times, _off), do: times
  defp round([[a, b, minutes] | links], times, off), do: round(links, times |> pass(a, b, minutes, off) |> pass(b, a, minutes, off), off)

  defp pass(times, a, b, minutes, off) do
    case times do
      %{^a => at} ->
        cond do
          a in off -> times
          Map.get(times, b, :never) <= at + minutes -> times
          true -> Map.put(times, b, at + minutes)
        end

      _ ->
        times
    end
  end
end
