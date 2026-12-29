import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

final class Prog {
  record Link(String a, String b, long minutes) {}
  record In(List<Link> links, String start, List<String> off) {}
  record Reached(String name, long at) {}
  record Out(List<Reached> times, List<String> missed) {}

  static boolean pass(Map<String, Long> times, In x, String from, String to, long minutes) {
    Long at = times.get(from);
    if (at == null || (!from.equals(x.start) && x.off.contains(from))) return false;
    Long known = times.get(to);
    if (known != null && known <= at + minutes) return false;
    times.put(to, at + minutes);
    return true;
  }

  static Out solve(In x) {
    var times = new HashMap<String, Long>();
    times.put(x.start, 0L);
    boolean changed = true;
    while (changed) {
      changed = false;
      for (var l : x.links) {
        if (pass(times, x, l.a, l.b, l.minutes)) changed = true;
        if (pass(times, x, l.b, l.a, l.minutes)) changed = true;
      }
    }
    var missed = new ArrayList<String>();
    for (var l : x.links) {
      if (!times.containsKey(l.a) && !missed.contains(l.a)) missed.add(l.a);
      if (!times.containsKey(l.b) && !missed.contains(l.b)) missed.add(l.b);
    }
    var reached = new ArrayList<Reached>(times.size());
    for (var t : times.entrySet()) reached.add(new Reached(t.getKey(), t.getValue()));
    reached.sort((p, q) -> p.at != q.at ? Long.compare(p.at, q.at) : p.name.compareTo(q.name));
    missed.sort(null);
    return new Out(reached, missed);
  }
}
