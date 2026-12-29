@fieldwise_init
struct In(Copyable):
    var debt: Int
    var percent: Int
    var pay: Int
    var extra: Dict[String, Int]


@fieldwise_init
struct Plan(ImplicitlyCopyable):
    var years: Int
    var interest: Int
    var last: Int


def solve(x: In) raises -> Optional[Plan]:
    var extra = Dict[Int, Int]()
    var last_extra = 0
    for e in x.extra.items():
        var year = Int(e.key)
        extra[year] = e.value
        last_extra = max(last_extra, year)
    var debt = x.debt
    var plan = Plan(0, 0, 0)
    while debt > 0:
        var before = debt
        plan.years += 1
        var added = (debt * x.percent * 2 + 100) // 200
        plan.interest += added
        debt += added
        plan.last = min(debt, x.pay + extra.get(plan.years, 0))
        debt -= plan.last
        if debt >= before and last_extra <= plan.years:
            return None
    return plan
