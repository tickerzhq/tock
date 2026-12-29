def solve(x)
  places = x["places"]
  inside = []
  earned = 0
  refused = 0
  x["events"].each do |at, what, car|
    i = inside.index { |parked| parked[0] == car }
    if what == "in"
      if i || inside.size >= places
        refused += 1
      else
        inside << [car, at]
      end
    elsif i
      stay = at - inside[i][1]
      earned += [12, 2 * ((stay + 59) / 60)].min if stay > 15
      inside.delete_at(i)
    end
  end
  { "earned" => earned, "refused" => refused, "inside" => inside.map(&:first) }
end
