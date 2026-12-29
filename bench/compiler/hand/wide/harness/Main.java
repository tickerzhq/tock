// Main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Supplier;

final class Main {
  static String whole;
  static int at;
  static StringBuilder out = new StringBuilder();
  static Object sink;

  static String text() { int end = whole.indexOf('\n', at); String s = whole.substring(at, end); at = end + 1; return s; }
  static long num() { return Long.parseLong(text()); }
  static long[] nums() { long[] v = new long[(int) num()]; for (int i = 0; i < v.length; i++) v[i] = num(); return v; }
  static <T> List<T> list(Supplier<T> read) { int n = (int) num(); List<T> v = new ArrayList<>(n); while (n-- > 0) v.add(read.get()); return v; }
  static Map<String, Long> map() { Map<String, Long> m = new HashMap<>(); for (long n = num(); n > 0; n--) { String k = text(); m.put(k, num()); } return m; }
  static <T> T opt(Supplier<T> read) { return num() == 1 ? read.get() : null; }
  static void put(long n) { out.append(n).append('\n'); }
  static void put(String s) { out.append(s).append('\n'); }
/*GLUE*/
  static List<Prog.IN> all() { at = 0; return list(Main::readIn); }
  static void save(String path) throws IOException { Files.writeString(Path.of(path), out); out.setLength(0); }

  public static void main(String[] a) throws IOException {
    whole = Files.readString(Path.of(a[0]));
    int reps = Integer.parseInt(a[1]), warm = Integer.parseInt(a[2]);
    var raw = all();
    put(raw.size());
    for (var x : raw) writeOut(Prog.solve(x));
    save("rows.txt");
    long ns = 0;
    for (int k = 0; k < reps + warm; k++) {
      var xs = all();
      long t = System.nanoTime();
      for (var x : xs) sink = Prog.solve(x);
      if (k >= warm) ns += System.nanoTime() - t;
    }
    put(ns);
    save("ns.txt");
  }
}
