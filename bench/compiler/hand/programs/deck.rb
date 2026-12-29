def solve(x)
  cards = x["cards"].dup
  x["do"].each do |step|
    what, arg = step.split
    case what
    when "cut"
      cards.rotate!(arg.to_i)
    when "deal"
      n = arg.to_i
      size = cards.size
      out = []
      pile = 0
      while pile < n && pile < size
        i = pile + (size - 1 - pile) / n * n
        while i >= 0
          out << cards[i]
          i -= n
        end
        pile += 1
      end
      cards = out
    when "flip"
      cards.reverse!
    when "burn"
      cards.shift
    else
      half = (cards.size + 1) / 2
      out = []
      half.times do |i|
        out << cards[i]
        out << cards[half + i] if half + i < cards.size
      end
      cards = out
    end
  end
  cards
end
