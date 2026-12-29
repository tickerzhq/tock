import java.util.Arrays;
import java.util.List;

final class Prog {
  record Guess(String letters, long black, long white) {}
  record In(String colors, List<Guess> guesses) {}
  record Out(long left, String first) {}

  static boolean fits(char[] letters, char[] secret, Guess turn) {
    String guess = turn.letters;
    int exact = 0, shared = 0;
    for (int i = 0; i < 3; i++) if (guess.charAt(i) == secret[i]) exact++;
    if (exact != turn.black) return false;
    for (char c : letters) {
      int g = 0, s = 0;
      for (int i = 0; i < 3; i++) {
        if (guess.charAt(i) == c) g++;
        if (secret[i] == c) s++;
      }
      shared += Math.min(g, s);
    }
    return shared - exact == turn.white;
  }

  static boolean fitsAll(char[] letters, char[] secret, List<Guess> guesses) {
    for (var g : guesses) if (!fits(letters, secret, g)) return false;
    return true;
  }

  static Out solve(In x) {
    char[] letters = x.colors.toCharArray();
    Arrays.sort(letters);
    long left = 0;
    String first = null;
    for (char a : letters) {
      for (char b : letters) {
        for (char c : letters) {
          char[] secret = {a, b, c};
          if (!fitsAll(letters, secret, x.guesses)) continue;
          left++;
          if (first == null) first = new String(secret);
        }
      }
    }
    return new Out(left, first);
  }
}
