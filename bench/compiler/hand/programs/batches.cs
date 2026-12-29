static class Prog {
  public record Move(string What, long N, long Price);
  public class Lot(long n, long price) { public long N = n; public readonly long Price = price; }
  public record Out(long Profit, long Missed, List<Lot> Left);

  public static Out Solve(List<Move> moves) {
    var stock = new List<Lot>();
    int head = 0;
    long held = 0, profit = 0, missed = 0;
    foreach (var m in moves) {
      long left = m.N;
      if (m.What == "buy") {
        stock.Add(new(m.N, m.Price));
        held += m.N;
      } else if (m.What == "sell") {
        if (held < m.N) {
          missed++;
          continue;
        }
        held -= m.N;
        while (left > 0) {
          var lot = stock[head];
          long take = Math.Min(left, lot.N);
          profit += take * (m.Price - lot.Price);
          lot.N -= take;
          left -= take;
          if (lot.N == 0) head++;
        }
      } else {
        while (left > 0 && stock.Count > head) {
          var lot = stock[^1];
          long take = Math.Min(left, lot.N);
          profit -= take * lot.Price;
          lot.N -= take;
          left -= take;
          held -= take;
          if (lot.N == 0) stock.RemoveAt(stock.Count - 1);
        }
      }
    }
    return new(profit, missed, stock[head..]);
  }
}
