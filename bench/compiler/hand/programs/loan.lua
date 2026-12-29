return function(x)
  local percent, pay = x.percent, x.pay
  local extra = {}
  local last_extra = 0
  for text, amount in pairs(x.extra) do
    local year = tonumber(text)
    extra[year] = amount
    last_extra = math.max(last_extra, year)
  end
  local debt = x.debt
  local years, interest, last = 0, 0, 0
  while debt > 0 do
    local before = debt
    years = years + 1
    local added = math.floor((debt * percent * 2 + 100) / 200)
    interest = interest + added
    debt = debt + added
    last = math.min(debt, pay + (extra[years] or 0))
    debt = debt - last
    if debt >= before and last_extra <= years then return nil end
  end
  return { years = years, interest = interest, last = last }
end
