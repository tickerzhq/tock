@fieldwise_init
struct Cell(ImplicitlyCopyable):
    var r: Int
    var c: Int


@fieldwise_init
struct In(Copyable):
    var rows: List[String]
    var start: Cell
    var goal: Cell


@fieldwise_init
struct Spot(ImplicitlyCopyable):
    var r: Int
    var c: Int
    var moves: Int
    var wait: Bool


def solve(x: In) raises -> Int:
    if x.start.r == x.goal.r and x.start.c == x.goal.c:
        return 0
    var jumps = [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)]
    var h = len(x.rows)
    var w = x.rows[0].byte_length()
    var seen = List[List[Bool]]()
    for _ in range(h):
        seen.append(List[Bool](length=w, fill=False))
    seen[x.start.r][x.start.c] = True
    var queue: List[Spot] = [Spot(x.start.r, x.start.c, 0, False)]
    var head = 0
    while head < len(queue):
        var s = queue[head]
        head += 1
        if s.wait:
            queue.append(Spot(s.r, s.c, s.moves + 1, False))
            continue
        for jump in jumps:
            var y = s.r + jump[0]
            var z = s.c + jump[1]
            if y < 0 or y >= h or z < 0 or z >= w or seen[y][z]:
                continue
            var cell = x.rows[y].as_bytes()[z]
            if cell == Byte(ord("#")):
                continue
            if y == x.goal.r and z == x.goal.c:
                return s.moves + 1
            seen[y][z] = True
            queue.append(Spot(y, z, s.moves + 1, cell == Byte(ord("~"))))
    return -1
