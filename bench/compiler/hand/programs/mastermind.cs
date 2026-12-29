static class Prog {
  public record Guess(string Letters, long Black, long White);
  public record In(string Colors, List<Guess> Guesses);
  public record Out(long Left, string? First);

  static bool Fits(char[] letters, ReadOnlySpan<char> secret, Guess turn) {
    string guess = turn.Letters;
    int exact = 0, shared = 0;
    for (int i = 0; i < 3; i++) if (guess[i] == secret[i]) exact++;
    if (exact != turn.Black) return false;
    foreach (char c in letters) {
      int g = 0, s = 0;
      for (int i = 0; i < 3; i++) {
        if (guess[i] == c) g++;
        if (secret[i] == c) s++;
      }
      shared += Math.Min(g, s);
    }
    return shared - exact == turn.White;
  }

  static bool FitsAll(char[] letters, ReadOnlySpan<char> secret, List<Guess> guesses) {
    foreach (var g in guesses) if (!Fits(letters, secret, g)) return false;
    return true;
  }

  public static Out Solve(In x) {
    char[] letters = x.Colors.ToCharArray();
    Array.Sort(letters);
    long left = 0;
    string? first = null;
    Span<char> secret = stackalloc char[3];
    foreach (char a in letters) {
      secret[0] = a;
      foreach (char b in letters) {
        secret[1] = b;
        foreach (char c in letters) {
          secret[2] = c;
          if (!FitsAll(letters, secret, x.Guesses)) continue;
          left++;
          first ??= new string(secret);
        }
      }
    }
    return new(left, first);
  }
}
