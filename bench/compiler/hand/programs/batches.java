import java.util.ArrayList;
import java.util.List;

final class Prog {
  record Move(String what, long n, long price) {}
  record Out(long profit, long missed, List<Lot> left) {}

  static final class Lot {
    long n;
    final long price;
    Lot(long n, long price) { this.n = n; this.price = price; }
    long n() { return n; }
    long price() { return price; }
  }

  static Out solve(List<Move> moves) {
    var stock = new ArrayList<Lot>();
    int head = 0;
    long held = 0, profit = 0, missed = 0;
    for (var m : moves) {
      long left = m.n;
      if (m.what.equals("buy")) {
        stock.add(new Lot(m.n, m.price));
        held += m.n;
      } else if (m.what.equals("sell")) {
        if (held < m.n) {
          missed++;
          continue;
        }
        held -= m.n;
        while (left > 0) {
          var lot = stock.get(head);
          long take = Math.min(left, lot.n);
          profit += take * (m.price - lot.price);
          lot.n -= take;
          left -= take;
          if (lot.n == 0) head++;
        }
      } else {
        while (left > 0 && stock.size() > head) {
          var lot = stock.getLast();
          long take = Math.min(left, lot.n);
          profit -= take * lot.price;
          lot.n -= take;
          left -= take;
          held -= take;
          if (lot.n == 0) stock.removeLast();
        }
      }
    }
    return new Out(profit, missed, stock.subList(head, stock.size()));
  }
}
