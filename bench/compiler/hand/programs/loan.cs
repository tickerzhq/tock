static class Prog {
  public record In(long Debt, long Percent, long Pay, Dictionary<string, long> Extra);
  public record Plan(long Years, long Interest, long Last);

  public static Plan? Solve(In x) {
    var extra = new Dictionary<long, long>();
    long lastExtra = 0;
    foreach (var (text, amount) in x.Extra) {
      long year = long.Parse(text);
      extra[year] = amount;
      lastExtra = Math.Max(lastExtra, year);
    }
    long debt = x.Debt, years = 0, interest = 0, last = 0;
    while (debt > 0) {
      long before = debt;
      years++;
      long added = (debt * x.Percent * 2 + 100) / 200;
      interest += added;
      debt += added;
      last = Math.Min(debt, x.Pay + extra.GetValueOrDefault(years));
      debt -= last;
      if (debt >= before && lastExtra <= years) return null;
    }
    return new(years, interest, last);
  }
}
