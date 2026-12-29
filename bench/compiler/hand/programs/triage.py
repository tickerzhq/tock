def solve(patients):
    seen = [False] * len(patients)
    visits = []
    now = 0
    while len(visits) < len(patients):
        pick = after = None
        top = first = 0
        for i, (_, arrives, urgency, _) in enumerate(patients):
            if seen[i]:
                continue
            if arrives > now:
                if after is None or arrives < after:
                    after = arrives
                continue
            level = urgency + (now - arrives) // 10
            if pick is None or level > top or (level == top and arrives < first):
                pick, top, first = i, level, arrives
        if pick is None:
            now = after
            continue
        seen[pick] = True
        visits.append((patients[pick][0], now))
        now += patients[pick][3]
    return visits
