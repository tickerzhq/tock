// main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
import Glibc

nonisolated(unsafe) var lines: IndexingIterator<[Substring]> = [Substring]().makeIterator()
nonisolated(unsafe) var out = ""
func text() -> String { String(lines.next()!) }
func num() -> Int { Int(lines.next()!)! }
func list<T>(_ read: () -> T) -> [T] { (0..<num()).map { _ in read() } }
func dict<T>(_ read: () -> T) -> [String: T] {
  var m: [String: T] = [:]
  for _ in 0..<num() { let k = text(); m[k] = read() }
  return m
}
func opt<T>(_ read: () -> T) -> T? { num() == 1 ? read() : nil }
func put(_ n: Int) { out += "\(n)\n" }
func put(_ s: String) { out += s; out += "\n" }
/*GLUE*/
func load(_ path: String) -> String {
  let f = fopen(path, "rb")!
  defer { fclose(f) }
  var bytes: [UInt8] = [], buffer = [UInt8](repeating: 0, count: 4096)
  while true {
    let n = fread(&buffer, 1, buffer.count, f)
    if n == 0 { return String(decoding: bytes, as: UTF8.self) }
    bytes += buffer[..<n]
  }
}
func save(_ path: String) {
  let f = fopen(path, "wb")!
  fputs(out, f)
  fclose(f)
  out = ""
}
@inline(never) func keep<T>(_ x: T) {}

@main struct Main {
  static func main() {
    let args = CommandLine.arguments, reps = Int(args[2])!, warm = Int(args[3])!
    let whole = load(args[1]).split(separator: "\n", omittingEmptySubsequences: false)
    lines = whole.makeIterator()
    let raw = list(readIn)
    put(raw.count)
    for x in raw { writeOut(solve(x)) }
    save("rows.txt")
    let clock = ContinuousClock()
    var ns: Int64 = 0
    for k in 0..<reps + warm {
      lines = whole.makeIterator()
      let xs = list(readIn), t = clock.now
      for x in xs { keep(solve(x)) }
      if k >= warm { ns += (clock.now - t).components.attoseconds / 1_000_000_000 }
    }
    put(Int(ns))
    save("ns.txt")
  }
}
