import java.util.ArrayList;
import java.util.List;

final class Prog {
  record Patient(String name, long arrives, long urgency, long needs) {}
  record Visit(String name, long at) {}

  static List<Visit> solve(List<Patient> patients) {
    int size = patients.size();
    var seen = new boolean[size];
    var visits = new ArrayList<Visit>();
    long now = 0;
    while (visits.size() < size) {
      int pick = -1;
      long top = 0, next = -1;
      for (int i = 0; i < size; i++) {
        if (seen[i]) continue;
        var p = patients.get(i);
        if (p.arrives > now) {
          if (next < 0 || p.arrives < next) next = p.arrives;
          continue;
        }
        long level = p.urgency + (now - p.arrives) / 10;
        if (pick < 0 || level > top || (level == top && p.arrives < patients.get(pick).arrives)) {
          pick = i;
          top = level;
        }
      }
      if (pick < 0) {
        now = next;
        continue;
      }
      seen[pick] = true;
      visits.add(new Visit(patients.get(pick).name, now));
      now += patients.get(pick).needs;
    }
    return visits;
  }
}
