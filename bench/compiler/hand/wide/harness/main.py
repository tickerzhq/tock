# main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
import sys
from time import perf_counter_ns

from prog import solve

lines = iter(())
out = []


def text():
    return next(lines)


def num():
    return int(next(lines))


def put(x):
    out.append(f"{x}\n")


#GLUE


def every(whole):
    global lines
    lines = iter(whole.split("\n"))
    return [read_in() for _ in range(num())]


def main():
    path, reps, warm = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    with open(path) as f:
        whole = f.read()
    raw = every(whole)
    put(len(raw))
    for x in raw:
        write_out(solve(x))
    with open("rows.txt", "w") as f:
        f.write("".join(out))
    ns = 0
    for k in range(reps + warm):
        xs = every(whole)
        t = perf_counter_ns()
        for x in xs:
            solve(x)
        if k >= warm:
            ns += perf_counter_ns() - t
    with open("ns.txt", "w") as f:
        f.write(f"{ns}\n")


main()
