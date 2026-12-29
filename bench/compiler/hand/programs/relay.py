def solve(x):
    links, start = x["links"], x["start"]
    off = set(x["off"]) - {start}
    times = {start: 0}

    def reach(a, b, minutes):
        at = times.get(a)
        if at is None or a in off:
            return False
        at += minutes
        known = times.get(b)
        if known is not None and known <= at:
            return False
        times[b] = at
        return True

    changed = True
    while changed:
        changed = False
        for a, b, minutes in links:
            if reach(a, b, minutes):
                changed = True
            if reach(b, a, minutes):
                changed = True
    missed = {name for a, b, _ in links for name in (a, b) if name not in times}
    return {"times": sorted(times.items(), key=lambda t: (t[1], t[0])), "missed": sorted(missed)}
