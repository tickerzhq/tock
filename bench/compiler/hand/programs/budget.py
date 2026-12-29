def solve(x):
    people = x["people"]
    balance = dict.fromkeys(people, 0)
    for cost in x["costs"]:
        shared = people if cost["for"] is None else cost["for"]
        each, extra = divmod(cost["amount"], len(shared))
        balance[cost["by"]] += cost["amount"]
        for i, name in enumerate(shared):
            balance[name] -= each + (i < extra)
    names = sorted(people)
    payments = []
    while True:
        payer = payee = None
        owes = owed = 0
        for name in names:
            b = balance[name]
            if b < owes:
                payer, owes = name, b
            if b > owed:
                payee, owed = name, b
        if payer is None or payee is None:
            return payments
        cents = min(-owes, owed)
        balance[payer] = owes + cents
        balance[payee] = owed - cents
        payments.append((payer, payee, cents))
