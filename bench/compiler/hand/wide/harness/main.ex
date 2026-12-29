# Main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
defmodule Main do
  defp text([s | rest]), do: {:binary.copy(s), rest}
  defp num([s | rest]), do: {String.to_integer(s), rest}

  defp list(ls, one) do
    {n, ls} = num(ls)
    times(n, ls, one, [])
  end

  defp times(0, ls, _one, done), do: {Enum.reverse(done), ls}

  defp times(n, ls, one, done) do
    {x, ls} = one.(ls)
    times(n - 1, ls, one, [x | done])
  end

  defp dict(ls, one) do
    {pairs, ls} = list(ls, fn ls ->
      {k, ls} = text(ls)
      {v, ls} = one.(ls)
      {{k, v}, ls}
    end)

    {Map.new(pairs), ls}
  end

  defp opt(ls, one) do
    case num(ls) do
      {1, ls} -> one.(ls)
      {0, ls} -> {nil, ls}
    end
  end

  defp put_list(v, one), do: [to_string(length(v)), "\n" | Enum.map(v, one)]
  defp put(x), do: [to_string(x), "\n"]
  #GLUE

  defp all(whole), do: elem(list(whole, &read_in/1), 0)

  def main do
    [path, reps, warm] = Enum.map(:init.get_plain_arguments(), &to_string/1)
    whole = path |> File.read!() |> String.split("\n")
    reps = String.to_integer(reps)
    warm = String.to_integer(warm)
    File.write!("rows.txt", put_list(all(whole), fn x -> write_out(Prog.solve(x)) end))
    File.write!("ns.txt", "#{passes(whole, reps + warm, reps, 0)}\n")
    System.halt(0)
  end

  defp passes(_whole, 0, _reps, ns), do: ns

  defp passes(whole, left, reps, ns) do
    xs = all(whole)
    t = :erlang.monotonic_time(:nanosecond)
    run(xs)
    spent = :erlang.monotonic_time(:nanosecond) - t
    passes(whole, left - 1, reps, if(left <= reps, do: ns + spent, else: ns))
  end

  defp run([]), do: :ok

  defp run([x | xs]) do
    Prog.solve(x)
    run(xs)
  end
end
