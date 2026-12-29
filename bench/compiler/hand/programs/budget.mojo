@fieldwise_init
struct Cost(Copyable):
    var by: String
    var amount: Int
    var shared: Optional[List[String]]


@fieldwise_init
struct In(Copyable):
    var people: List[String]
    var costs: List[Cost]


@fieldwise_init
struct Payment(Copyable):
    var payer: String
    var payee: String
    var cents: Int


def share(mut balance: Dict[String, Int], cost: Cost, names: List[String]) raises:
    var each = cost.amount // len(names)
    var extra = cost.amount % len(names)
    balance[cost.by] += cost.amount
    for i in range(len(names)):
        balance[names[i]] -= each + Int(i < extra)


def solve(x: In) raises -> List[Payment]:
    var balance = Dict[String, Int]()
    for name in x.people:
        balance[name] = 0
    for cost in x.costs:
        if cost.shared:
            share(balance, cost, cost.shared.value())
        else:
            share(balance, cost, x.people)
    var names = x.people.copy()
    sort(names)
    var payments = List[Payment]()
    while True:
        var payer = -1
        var payee = -1
        var owes = 0
        var owed = 0
        for i in range(len(names)):
            var b = balance[names[i]]
            if b < owes:
                payer = i
                owes = b
            if b > owed:
                payee = i
                owed = b
        if payer < 0 or payee < 0:
            return payments^
        var cents = min(-owes, owed)
        balance[names[payer]] = owes + cents
        balance[names[payee]] = owed - cents
        payments.append(Payment(names[payer], names[payee], cents))
