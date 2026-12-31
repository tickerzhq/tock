# main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
import std/[monotimes, options, os, strutils, tables]
include prog

var lines: seq[string]
var at = 0
var outText = ""
proc text(): string = (result = lines[at]; inc at)
proc num(): int = parseInt(text())
template list(read: untyped): untyped =
  block:
    var v: seq[typeof(read)]
    for i in 1 .. num(): v.add read
    v
template dict(read: untyped): untyped =
  block:
    var m: Table[string, typeof(read)]
    for i in 1 .. num():
      let k = text()
      m[k] = read
    m
template opt(read: untyped): untyped = (if num() == 1: some(read) else: none(typeof(read)))
proc put(n: int) = (outText.addInt n; outText.add '\n')
proc put(s: string) = (outText.add s; outText.add '\n')
#GLUE
proc keep[T](x: T) {.noinline.} = {.emit: "asm volatile(\"\" : : \"r\"(&`x`) : \"memory\");".}

proc main() =
  let whole = readFile(paramStr(1)).split('\n')
  let reps = parseInt(paramStr(2))
  let warm = parseInt(paramStr(3))
  lines = whole
  let raw = list(readIn())
  put raw.len
  for x in raw: writeOut(solve(x))
  writeFile("rows.txt", outText)
  var ns = 0'i64
  for k in 0 ..< reps + warm:
    at = 0
    let xs = list(readIn())
    let t = getMonoTime()
    for x in xs: keep(solve(x))
    if k >= warm: ns += getMonoTime().ticks - t.ticks
  writeFile("ns.txt", $ns & "\n")

main()
