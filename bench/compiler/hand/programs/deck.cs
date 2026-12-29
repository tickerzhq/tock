static class Prog {
  public record In(List<long> Cards, List<string> Steps);

  public static List<long> Solve(In x) {
    var cards = new List<long>(x.Cards);
    foreach (string step in x.Steps) {
      int size = cards.Count;
      if (step.StartsWith("cut ", StringComparison.Ordinal)) {
        int n = int.Parse(step.AsSpan(4)), at = n < 0 ? size + n : n;
        cards = [.. cards[at..], .. cards[..at]];
      } else if (step.StartsWith("deal ", StringComparison.Ordinal)) {
        int n = int.Parse(step.AsSpan(5));
        var dealt = new List<long>();
        for (int pile = 0; pile < Math.Min(n, size); pile++) {
          for (int i = pile + (size - 1 - pile) / n * n; i >= 0; i -= n) dealt.Add(cards[i]);
        }
        cards = dealt;
      } else if (step == "flip") {
        cards.Reverse();
      } else if (step == "burn") {
        if (size > 0) cards.RemoveAt(0);
      } else {
        int half = (size + 1) / 2;
        var mixed = new List<long>();
        for (int i = 0; i < half; i++) {
          mixed.Add(cards[i]);
          if (half + i < size) mixed.Add(cards[half + i]);
        }
        cards = mixed;
      }
    }
    return cards;
  }
}
