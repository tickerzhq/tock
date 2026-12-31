static class Prog {
  public record Link(string A, string B, long Minutes);
  public record In(List<Link> Links, string Start, List<string> Off);
  public record Reached(string Name, long At);
  public record Out(List<Reached> Times, List<string> Missed);

  static bool Pass(Dictionary<string, long> times, In x, string from, string to, long minutes) {
    if (!times.TryGetValue(from, out long at) || (from != x.Start && x.Off.Contains(from))) return false;
    if (times.TryGetValue(to, out long known) && known <= at + minutes) return false;
    times[to] = at + minutes;
    return true;
  }

  public static Out Solve(In x) {
    var times = new Dictionary<string, long> { [x.Start] = 0 };
    bool changed = true;
    while (changed) {
      changed = false;
      foreach (var l in x.Links) {
        if (Pass(times, x, l.A, l.B, l.Minutes)) changed = true;
        if (Pass(times, x, l.B, l.A, l.Minutes)) changed = true;
      }
    }
    var missed = new List<string>();
    foreach (var l in x.Links) {
      if (!times.ContainsKey(l.A) && !missed.Contains(l.A)) missed.Add(l.A);
      if (!times.ContainsKey(l.B) && !missed.Contains(l.B)) missed.Add(l.B);
    }
    var reached = new List<Reached>(times.Count);
    foreach (var (name, at) in times) reached.Add(new(name, at));
    reached.Sort((p, q) => p.At != q.At ? p.At.CompareTo(q.At) : string.CompareOrdinal(p.Name, q.Name));
    missed.Sort(string.CompareOrdinal);
    return new(reached, missed);
  }
}
