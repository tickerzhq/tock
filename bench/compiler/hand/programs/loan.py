def solve(x):
    percent, pay = x["percent"], x["pay"]
    extra = {int(year): amount for year, amount in x["extra"].items()}
    last_extra = max(extra, default=0)
    debt = x["debt"]
    years = interest = last = 0
    while debt > 0:
        before = debt
        years += 1
        added = (debt * percent * 2 + 100) // 200
        interest += added
        debt += added
        last = min(debt, pay + extra.get(years, 0))
        debt -= last
        if debt >= before and last_extra <= years:
            return None
    return {"years": years, "interest": interest, "last": last}
