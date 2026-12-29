import java.util.HashMap;
import java.util.Map;

final class Prog {
  record In(long debt, long percent, long pay, Map<String, Long> extra) {}
  record Plan(long years, long interest, long last) {}

  static Plan solve(In x) {
    var extra = new HashMap<Long, Long>();
    long lastExtra = 0;
    for (var e : x.extra.entrySet()) {
      long year = Long.parseLong(e.getKey());
      extra.put(year, e.getValue());
      lastExtra = Math.max(lastExtra, year);
    }
    long debt = x.debt, years = 0, interest = 0, last = 0;
    while (debt > 0) {
      long before = debt;
      years++;
      long added = (debt * x.percent * 2 + 100) / 200;
      interest += added;
      debt += added;
      last = Math.min(debt, x.pay + extra.getOrDefault(years, 0L));
      debt -= last;
      if (debt >= before && lastExtra <= years) return null;
    }
    return new Plan(years, interest, last);
  }
}
