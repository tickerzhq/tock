import java.util.Arrays;
import java.util.List;

final class Prog {
  record In(long[] cards, List<String> steps) {}

  static long[] solve(In x) {
    long[] cards = x.cards.clone();
    for (String step : x.steps) {
      int size = cards.length;
      if (step.startsWith("cut ")) {
        int n = Integer.parseInt(step.substring(4)), at = n < 0 ? size + n : n;
        var out = new long[size];
        System.arraycopy(cards, at, out, 0, size - at);
        System.arraycopy(cards, 0, out, size - at, at);
        cards = out;
      } else if (step.startsWith("deal ")) {
        int n = Integer.parseInt(step.substring(5)), k = 0;
        var out = new long[size];
        for (int pile = 0; pile < Math.min(n, size); pile++) {
          for (int i = pile + (size - 1 - pile) / n * n; i >= 0; i -= n) out[k++] = cards[i];
        }
        cards = out;
      } else if (step.equals("flip")) {
        for (int i = 0, j = size - 1; i < j; i++, j--) {
          long card = cards[i];
          cards[i] = cards[j];
          cards[j] = card;
        }
      } else if (step.equals("burn")) {
        if (size > 0) cards = Arrays.copyOfRange(cards, 1, size);
      } else {
        int half = (size + 1) / 2, k = 0;
        var out = new long[size];
        for (int i = 0; i < half; i++) {
          out[k++] = cards[i];
          if (half + i < size) out[k++] = cards[half + i];
        }
        cards = out;
      }
    }
    return cards;
  }
}
