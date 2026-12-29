# main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
from std.benchmark import keep
from std.sys import argv
from std.time import perf_counter_ns
from prog import *


struct Reader(Movable):
    var lines: List[String]
    var at: Int

    def __init__(out self, whole: String):
        self.lines = [String(line) for line in whole.split("\n")]
        self.at = 0

    def text(mut self) -> String:
        self.at += 1
        return self.lines[self.at - 1]

    def num(mut self) raises -> Int:
        self.at += 1
        return Int(self.lines[self.at - 1])
#GLUE


def every(mut r: Reader) raises -> List[IN]:
    r.at = 0
    var xs = List[IN]()
    for _ in range(r.num()):
        xs.append(read_in(r))
    return xs^


def main() raises:
    var reps = Int(argv()[2])
    var warm = Int(argv()[3])
    var whole: String
    with open(argv()[1], "r") as f:
        whole = f.read()
    var r = Reader(whole)
    var raw = every(r)
    var out = String(len(raw)) + "\n"
    for x in raw:
        write_out(out, solve(x))
    with open("rows.txt", "w") as f:
        f.write(out)
    var ns = 0
    for k in range(reps + warm):
        var xs = every(r)
        var t = perf_counter_ns()
        for x in xs:
            var answer = solve(x)
            keep(answer)
        if k >= warm:
            ns += Int(perf_counter_ns() - t)
    with open("ns.txt", "w") as f:
        f.write(String(ns) + "\n")
