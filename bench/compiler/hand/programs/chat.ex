defmodule Prog do
  def solve(messages), do: messages |> Enum.reduce([], &add/2) |> Enum.reverse()

  defp add([at, who, full], blocks) do
    case {split(full), blocks} do
      {{nil, text}, [%{"who" => ^who, "to" => to} = last | rest]} when at - to <= 5 ->
        [%{last | "to" => at, "text" => last["text"] <> " / " <> text} | rest]

      {{reply, text}, _} ->
        [%{"who" => who, "from" => at, "to" => at, "text" => text, "reply" => reply} | blocks]
    end
  end

  defp split("@" <> rest = full) do
    case :binary.split(rest, " ") do
      [name, text] when name != "" -> {name, text}
      _ -> {nil, full}
    end
  end

  defp split(full), do: {nil, full}
end
