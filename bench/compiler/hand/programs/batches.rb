def solve(moves)
  stock = []
  head = held = profit = missed = 0
  moves.each do |what, n, price|
    left = n
    case what
    when "buy"
      stock << [n, price]
      held += n
    when "sell"
      if held < n
        missed += 1
        next
      end
      held -= n
      while left > 0
        lot = stock[head]
        take = [left, lot[0]].min
        profit += take * (price - lot[1])
        lot[0] -= take
        left -= take
        head += 1 if lot[0] == 0
      end
    else
      while left > 0 && stock.size > head
        lot = stock.last
        take = [left, lot[0]].min
        profit -= take * lot[1]
        lot[0] -= take
        left -= take
        held -= take
        stock.pop if lot[0] == 0
      end
    end
  end
  { "profit" => profit, "missed" => missed, "left" => stock.drop(head) }
end
