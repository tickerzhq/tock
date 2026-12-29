defmodule Prog do
  def solve(patients), do: go(patients, 0)

  defp go([], _now), do: []

  defp go(waiting, now) do
    case pick(waiting, now, nil, 0) do
      nil ->
        go(waiting, waiting |> Enum.map(fn [_, arrives, _, _] -> arrives end) |> Enum.min())

      [name, _, _, needs] = patient ->
        [[name, now] | go(List.delete(waiting, patient), now + needs)]
    end
  end

  defp pick([], _now, best, _top), do: best
  defp pick([[_, arrives, _, _] | rest], now, best, top) when arrives > now, do: pick(rest, now, best, top)

  defp pick([[_, arrives, urgency, _] = patient | rest], now, best, top) do
    level = urgency + div(now - arrives, 10)

    if best == nil or level > top or (level == top and arrives < arrival(best)),
      do: pick(rest, now, patient, level),
      else: pick(rest, now, best, top)
  end

  defp arrival([_, arrives, _, _]), do: arrives
end
