def solve(x):
    inside = []
    earned = refused = 0
    for at, what, car in x["events"]:
        i = next((i for i, parked in enumerate(inside) if parked[0] == car), None)
        if what == "in":
            if i is not None or len(inside) >= x["places"]:
                refused += 1
            else:
                inside.append((car, at))
        elif i is not None:
            stay = at - inside[i][1]
            if stay > 15:
                earned += min(12, 2 * ((stay + 59) // 60))
            del inside[i]
    return {"earned": earned, "refused": refused, "inside": [car for car, _ in inside]}
