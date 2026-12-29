static class Prog {
  public record In(long Seats, Dictionary<string, long> Votes, long Bar);
  public record Won(string Name, long Seats);
  class Party(string name, long votes) { public readonly string Name = name; public readonly long Votes = votes; public long Seats; }

  public static List<Won> Solve(In x) {
    long all = 0;
    foreach (long n in x.Votes.Values) all += n;
    var parties = new List<Party>();
    foreach (var (name, n) in x.Votes) if (n * 100 >= x.Bar * all) parties.Add(new(name, n));
    if (parties.Count == 0) return [];
    parties.Sort((a, b) => string.CompareOrdinal(a.Name, b.Name));
    for (long i = 0; i < x.Seats; i++) {
      var best = parties[0];
      for (int j = 1; j < parties.Count; j++) {
        var p = parties[j];
        long l = p.Votes * (best.Seats + 1), r = best.Votes * (p.Seats + 1);
        if (l > r || (l == r && p.Votes > best.Votes)) best = p;
      }
      best.Seats++;
    }
    var won = new List<Won>();
    foreach (var p in parties) if (p.Seats > 0) won.Add(new(p.Name, p.Seats));
    won.Sort((a, b) => a.Seats != b.Seats ? b.Seats.CompareTo(a.Seats) : string.CompareOrdinal(a.Name, b.Name));
    return won;
  }
}
