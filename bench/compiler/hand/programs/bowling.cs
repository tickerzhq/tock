static class Prog {
  public static List<long> Solve(List<long> balls) {
    var totals = new List<long>();
    int i = 0;
    long total = 0;
    for (int frame = 0; frame < 10; frame++) {
      bool strike = i < balls.Count && balls[i] == 10;
      bool spare = !strike && i + 1 < balls.Count && balls[i] + balls[i + 1] == 10;
      int n = strike || spare ? 3 : 2;
      if (i + n > balls.Count) break;
      for (int j = i; j < i + n; j++) total += balls[j];
      totals.Add(total);
      i += strike ? 1 : 2;
    }
    return totals;
  }
}
