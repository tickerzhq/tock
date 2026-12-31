static class Prog {
  public record Event(long At, string What, string Car);
  public record In(long Places, List<Event> Events);
  public record Out(long Earned, long Refused, List<string> Inside);
  record struct Parked(string Car, long Since);

  public static Out Solve(In x) {
    var inside = new List<Parked>();
    long earned = 0, refused = 0;
    foreach (var e in x.Events) {
      int i = inside.FindIndex(p => p.Car == e.Car);
      if (e.What == "in") {
        if (i >= 0 || inside.Count >= x.Places) refused++;
        else inside.Add(new(e.Car, e.At));
      } else if (i >= 0) {
        long stay = e.At - inside[i].Since;
        if (stay > 15) earned += Math.Min(12, 2 * ((stay + 59) / 60));
        inside.RemoveAt(i);
      }
    }
    return new(earned, refused, inside.ConvertAll(p => p.Car));
  }
}
