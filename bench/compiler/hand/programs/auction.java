import java.util.HashMap;
import java.util.List;

final class Prog {
  record Bid(String who, long amount) {}
  record In(long reserve, List<Bid> bids) {}
  record Sale(String winner, long pays) {}

  static Sale solve(In x) {
    var last = new HashMap<String, Integer>();
    for (int i = 0; i < x.bids.size(); i++) last.put(x.bids.get(i).who, i);
    Bid best = null;
    long second = x.reserve;
    for (int i = 0; i < x.bids.size(); i++) {
      var bid = x.bids.get(i);
      if (bid.amount < x.reserve || last.get(bid.who) != i) continue;
      if (best == null) {
        best = bid;
      } else if (bid.amount > best.amount) {
        second = best.amount;
        best = bid;
      } else {
        second = Math.max(second, bid.amount);
      }
    }
    return best == null ? null : new Sale(best.who, second);
  }
}
