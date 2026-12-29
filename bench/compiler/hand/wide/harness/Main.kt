// Main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
import java.io.File

var whole = ""
var at = 0
val out = StringBuilder()
@JvmField var sink: Any? = null

fun text(): String { val end = whole.indexOf('\n', at); val s = whole.substring(at, end); at = end + 1; return s }
fun num() = text().toLong()
fun nums() = LongArray(num().toInt()) { num() }
fun <T> list(read: () -> T): List<T> { val n = num().toInt(); val v = ArrayList<T>(n); repeat(n) { v.add(read()) }; return v }
fun <T> dict(read: () -> T): Map<String, T> { val m = HashMap<String, T>(); repeat(num().toInt()) { val k = text(); m[k] = read() }; return m }
fun <T> opt(read: () -> T): T? = if (num() == 1L) read() else null
fun put(n: Long) { out.append(n).append('\n') }
fun put(s: String) { out.append(s).append('\n') }
/*GLUE*/
fun all(): List<IN> { at = 0; return list(::readIn) }
fun save(path: String) { File(path).writeText(out.toString()); out.setLength(0) }

fun main(a: Array<String>) {
  whole = File(a[0]).readText()
  val reps = a[1].toInt()
  val warm = a[2].toInt()
  val raw = all()
  put(raw.size.toLong())
  for (x in raw) writeOut(solve(x))
  save("rows.txt")
  var ns = 0L
  for (k in 0 until reps + warm) {
    val xs = all()
    val t = System.nanoTime()
    for (x in xs) sink = solve(x)
    if (k >= warm) ns += System.nanoTime() - t
  }
  put(ns)
  save("ns.txt")
}
