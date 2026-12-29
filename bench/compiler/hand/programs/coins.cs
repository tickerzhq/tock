static class Prog {
  public record In(Dictionary<string, long> Coins, long Pay);
  public record Used(long Value, long Count);
  record struct Coin(long Value, long Have);
  class Best { public long N = -1; public long[] Counts = []; }

  static void Search(List<Coin> coins, int i, long left, long n, long[] used, Best best) {
    if (best.N >= 0 && n >= best.N) return;
    if (left == 0) {
      best.N = n;
      best.Counts = [.. used];
      return;
    }
    if (i == coins.Count) return;
    var (value, have) = coins[i];
    for (long k = Math.Min(have, left / value); k >= 0; k--) {
      used[i] = k;
      Search(coins, i + 1, left - k * value, n + k, used, best);
    }
  }

  public static List<Used>? Solve(In x) {
    var coins = new List<Coin>();
    foreach (var (value, have) in x.Coins) coins.Add(new(long.Parse(value), have));
    coins.Sort((a, b) => b.Value.CompareTo(a.Value));
    var best = new Best();
    Search(coins, 0, x.Pay, 0, new long[coins.Count], best);
    if (best.N < 0) return null;
    var used = new List<Used>();
    for (int i = 0; i < coins.Count; i++) if (best.Counts[i] > 0) used.Add(new(coins[i].Value, best.Counts[i]));
    return used;
  }
}
