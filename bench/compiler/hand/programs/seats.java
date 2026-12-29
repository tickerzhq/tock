import java.util.ArrayList;
import java.util.List;
import java.util.Map;

final class Prog {
  record In(long seats, Map<String, Long> votes, long bar) {}
  record Won(String name, long seats) {}

  static final class Party {
    final String name;
    final long votes;
    long seats;
    Party(String name, long votes) { this.name = name; this.votes = votes; }
  }

  static List<Won> solve(In x) {
    long all = 0;
    for (long n : x.votes.values()) all += n;
    var parties = new ArrayList<Party>();
    for (var v : x.votes.entrySet()) {
      if (v.getValue() * 100 >= x.bar * all) parties.add(new Party(v.getKey(), v.getValue()));
    }
    var out = new ArrayList<Won>();
    if (parties.isEmpty()) return out;
    parties.sort((a, b) -> a.name.compareTo(b.name));
    for (long i = 0; i < x.seats; i++) {
      var best = parties.get(0);
      for (int j = 1; j < parties.size(); j++) {
        var p = parties.get(j);
        long l = p.votes * (best.seats + 1), r = best.votes * (p.seats + 1);
        if (l > r || (l == r && p.votes > best.votes)) best = p;
      }
      best.seats++;
    }
    for (var p : parties) if (p.seats > 0) out.add(new Won(p.name, p.seats));
    out.sort((a, b) -> a.seats != b.seats ? Long.compare(b.seats, a.seats) : a.name.compareTo(b.name));
    return out;
  }
}
