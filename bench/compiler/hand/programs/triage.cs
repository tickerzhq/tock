static class Prog {
  public record Patient(string Name, long Arrives, long Urgency, long Needs);
  public record Visit(string Name, long At);

  public static List<Visit> Solve(List<Patient> patients) {
    var seen = new bool[patients.Count];
    var visits = new List<Visit>();
    long now = 0;
    while (visits.Count < patients.Count) {
      int pick = -1;
      long top = 0, next = -1;
      for (int i = 0; i < seen.Length; i++) {
        if (seen[i]) continue;
        var p = patients[i];
        if (p.Arrives > now) {
          if (next < 0 || p.Arrives < next) next = p.Arrives;
          continue;
        }
        long level = p.Urgency + (now - p.Arrives) / 10;
        if (pick < 0 || level > top || (level == top && p.Arrives < patients[pick].Arrives)) {
          pick = i;
          top = level;
        }
      }
      if (pick < 0) {
        now = next;
        continue;
      }
      seen[pick] = true;
      visits.Add(new(patients[pick].Name, now));
      now += patients[pick].Needs;
    }
    return visits;
  }
}
