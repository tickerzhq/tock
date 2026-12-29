defmodule Prog do
  @jumps [{1, 2}, {2, 1}, {-1, 2}, {-2, 1}, {1, -2}, {2, -1}, {-1, -2}, {-2, -1}]

  def solve(%{"from" => same, "to" => same}), do: 0

  def solve(%{"rows" => rows, "from" => [r, c], "to" => [to_r, to_c]}) do
    grid = List.to_tuple(rows)
    board = {grid, tuple_size(grid), byte_size(elem(grid, 0)), to_r, to_c}
    search([{r, c, 0, false}], [], %{{r, c} => true}, board)
  end

  defp search([], [], _seen, _board), do: -1
  defp search([], later, seen, board), do: search(Enum.reverse(later), [], seen, board)
  defp search([{r, c, moves, true} | now], later, seen, board), do: search(now, [{r, c, moves + 1, false} | later], seen, board)

  defp search([{r, c, moves, false} | now], later, seen, board) do
    case jump(@jumps, r, c, moves + 1, later, seen, board) do
      {later, seen} -> search(now, later, seen, board)
      found -> found
    end
  end

  defp jump([], _r, _c, _moves, later, seen, _board), do: {later, seen}

  defp jump([{dr, dc} | jumps], r, c, moves, later, seen, {grid, h, w, to_r, to_c} = board) do
    y = r + dr
    z = c + dc

    if y < 0 or y >= h or z < 0 or z >= w or is_map_key(seen, {y, z}) do
      jump(jumps, r, c, moves, later, seen, board)
    else
      case :binary.at(elem(grid, y), z) do
        ?# -> jump(jumps, r, c, moves, later, seen, board)
        _ when y == to_r and z == to_c -> moves
        cell -> jump(jumps, r, c, moves, [{y, z, moves, cell == ?~} | later], Map.put(seen, {y, z}, true), board)
      end
    end
  end
end
