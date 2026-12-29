JUMPS = ((1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1))


def solve(x):
    rows = x["rows"]
    r, c = x["from"]
    to_r, to_c = x["to"]
    if r == to_r and c == to_c:
        return 0
    h, w = len(rows), len(rows[0])
    seen = [[False] * w for _ in range(h)]
    seen[r][c] = True
    queue = [(r, c, 0, False)]
    for r, c, moves, wait in queue:
        if wait:
            queue.append((r, c, moves + 1, False))
            continue
        for dr, dc in JUMPS:
            y = r + dr
            z = c + dc
            if not (0 <= y < h and 0 <= z < w) or seen[y][z]:
                continue
            cell = rows[y][z]
            if cell == "#":
                continue
            if y == to_r and z == to_c:
                return moves + 1
            seen[y][z] = True
            queue.append((y, z, moves + 1, cell == "~"))
    return -1
