static class Prog {
  public record Bid(string Who, long Amount);
  public record In(long Reserve, List<Bid> Bids);
  public record Sale(string Winner, long Pays);

  public static Sale? Solve(In x) {
    var last = new Dictionary<string, int>();
    for (int i = 0; i < x.Bids.Count; i++) last[x.Bids[i].Who] = i;
    Bid? best = null;
    long second = x.Reserve;
    for (int i = 0; i < x.Bids.Count; i++) {
      var bid = x.Bids[i];
      if (bid.Amount < x.Reserve || last[bid.Who] != i) continue;
      if (best is null) {
        best = bid;
      } else if (bid.Amount > best.Amount) {
        second = best.Amount;
        best = bid;
      } else {
        second = Math.Max(second, bid.Amount);
      }
    }
    return best is null ? null : new(best.Who, second);
  }
}
