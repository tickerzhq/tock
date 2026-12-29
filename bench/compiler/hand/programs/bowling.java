import java.util.Arrays;

final class Prog {
  static long[] solve(long[] balls) {
    var totals = new long[10];
    int frames = 0, i = 0;
    long total = 0;
    while (frames < 10) {
      boolean strike = i < balls.length && balls[i] == 10;
      boolean spare = !strike && i + 1 < balls.length && balls[i] + balls[i + 1] == 10;
      int n = strike || spare ? 3 : 2;
      if (i + n > balls.length) break;
      for (int j = i; j < i + n; j++) total += balls[j];
      totals[frames++] = total;
      i += strike ? 1 : 2;
    }
    return Arrays.copyOf(totals, frames);
  }
}
