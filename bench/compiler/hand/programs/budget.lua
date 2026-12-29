return function(x)
  local people = x.people
  local balance = {}
  local names = {}
  for i, name in ipairs(people) do
    balance[name] = 0
    names[i] = name
  end
  for _, cost in ipairs(x.costs) do
    local shared = cost["for"] or people
    local each, extra = math.floor(cost.amount / #shared), cost.amount % #shared
    balance[cost.by] = balance[cost.by] + cost.amount
    for i, name in ipairs(shared) do
      balance[name] = balance[name] - each - (i <= extra and 1 or 0)
    end
  end
  table.sort(names)
  local payments = {}
  while true do
    local payer, payee
    local owes, owed = 0, 0
    for i = 1, #names do
      local b = balance[names[i]]
      if b < owes then payer, owes = names[i], b end
      if b > owed then payee, owed = names[i], b end
    end
    if not payer or not payee then return payments end
    local cents = math.min(-owes, owed)
    balance[payer] = owes + cents
    balance[payee] = owed - cents
    payments[#payments + 1] = { payer, payee, cents }
  end
end
