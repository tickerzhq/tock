def solve(x)
  percent = x["percent"]
  pay = x["pay"]
  extra = x["extra"].transform_keys(&:to_i)
  last_extra = extra.keys.max || 0
  debt = x["debt"]
  years = interest = last = 0
  while debt > 0
    before = debt
    years += 1
    added = (debt * percent * 2 + 100) / 200
    interest += added
    debt += added
    last = [debt, pay + extra.fetch(years, 0)].min
    debt -= last
    return nil if debt >= before && last_extra <= years
  end
  { "years" => years, "interest" => interest, "last" => last }
end
