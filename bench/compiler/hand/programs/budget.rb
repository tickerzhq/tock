def solve(x)
  people = x["people"]
  balance = {}
  people.each { |name| balance[name] = 0 }
  x["costs"].each do |cost|
    shared = cost["for"] || people
    each, extra = cost["amount"].divmod(shared.size)
    balance[cost["by"]] += cost["amount"]
    shared.each_with_index { |name, i| balance[name] -= i < extra ? each + 1 : each }
  end
  names = people.sort
  payments = []
  loop do
    payer = payee = nil
    owes = owed = 0
    names.each do |name|
      b = balance[name]
      if b < owes
        payer = name
        owes = b
      end
      if b > owed
        payee = name
        owed = b
      end
    end
    return payments if payer.nil? || payee.nil?
    cents = [-owes, owed].min
    balance[payer] = owes + cents
    balance[payee] = owed - cents
    payments << [payer, payee, cents]
  end
end
