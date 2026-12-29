// Main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
using System.Diagnostics;
using System.Text;

static class Program {
  static string whole = "";
  static int at;
  static readonly StringBuilder Out = new();
  static OUT? sink;

  static string Text() { int end = whole.IndexOf('\n', at); string s = whole[at..end]; at = end + 1; return s; }
  static long Num() => long.Parse(Text());
  static List<T> List<T>(Func<T> read) { int n = (int)Num(); var v = new List<T>(n); while (n-- > 0) v.Add(read()); return v; }
  static Dictionary<string, T> Map<T>(Func<T> read) { var m = new Dictionary<string, T>(); for (long n = Num(); n > 0; n--) { string k = Text(); m[k] = read(); } return m; }
  static T? Opt<T>(Func<T> read) where T : class => Num() == 1 ? read() : null;
  static void Put(long n) => Out.Append(n).Append('\n');
  static void Put(string s) => Out.Append(s).Append('\n');
/*GLUE*/
  static List<IN> All() { at = 0; return List(ReadIn); }
  static void Save(string path) { File.WriteAllText(path, Out.ToString()); Out.Clear(); }

  static void Main(string[] a) {
    whole = File.ReadAllText(a[0]);
    int reps = int.Parse(a[1]), warm = int.Parse(a[2]);
    var raw = All();
    Put(raw.Count);
    foreach (var x in raw) WriteOut(Prog.Solve(x));
    Save("rows.txt");
    long ticks = 0;
    for (int k = 0; k < reps + warm; k++) {
      var xs = All();
      long t = Stopwatch.GetTimestamp();
      foreach (var x in xs) sink = Prog.Solve(x);
      if (k >= warm) ticks += Stopwatch.GetTimestamp() - t;
    }
    Put(ticks * 1_000_000_000L / Stopwatch.Frequency);
    Save("ns.txt");
  }
}
