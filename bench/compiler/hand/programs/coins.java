import java.util.ArrayList;
import java.util.List;
import java.util.Map;

final class Prog {
  record In(Map<String, Long> coins, long pay) {}
  record Coin(long value, long have) {}
  record Used(long value, long count) {}

  static final class Best {
    long n = -1;
    long[] counts;
  }

  static void search(List<Coin> coins, int i, long left, long n, long[] used, Best best) {
    if (best.n >= 0 && n >= best.n) return;
    if (left == 0) {
      best.n = n;
      best.counts = used.clone();
      return;
    }
    if (i == coins.size()) return;
    var coin = coins.get(i);
    for (long k = Math.min(coin.have, left / coin.value); k >= 0; k--) {
      used[i] = k;
      search(coins, i + 1, left - k * coin.value, n + k, used, best);
    }
  }

  static List<Used> solve(In x) {
    var coins = new ArrayList<Coin>();
    for (var c : x.coins.entrySet()) coins.add(new Coin(Long.parseLong(c.getKey()), c.getValue()));
    coins.sort((a, b) -> Long.compare(b.value, a.value));
    var best = new Best();
    search(coins, 0, x.pay, 0, new long[coins.size()], best);
    if (best.n < 0) return null;
    var out = new ArrayList<Used>();
    for (int i = 0; i < coins.size(); i++) {
      if (best.counts[i] > 0) out.add(new Used(coins.get(i).value, best.counts[i]));
    }
    return out;
  }
}
