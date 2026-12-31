#include <algorithm>
#include <array>
#include <optional>
#include <string>
#include <vector>

struct Guess { std::string letters; long black, white; };
struct In { std::string colors; std::vector<Guess> guesses; };
struct Out { long left = 0; std::optional<std::string> first; };

static bool fits(const std::string &letters, const std::array<char, 3> &secret, const Guess &turn) {
  const std::string &guess = turn.letters;
  long exact = 0, shared = 0;
  for (int i = 0; i < 3; i++) exact += guess[i] == secret[i];
  if (exact != turn.black) return false;
  for (char c : letters) {
    long g = 0, s = 0;
    for (int i = 0; i < 3; i++) {
      g += guess[i] == c;
      s += secret[i] == c;
    }
    shared += std::min(g, s);
  }
  return shared - exact == turn.white;
}

Out solve(const In &x) {
  std::string letters = x.colors;
  std::ranges::sort(letters);
  Out out;
  for (char a : letters) {
    for (char b : letters) {
      for (char c : letters) {
        std::array secret{a, b, c};
        if (!std::ranges::all_of(x.guesses, [&](const Guess &g) { return fits(letters, secret, g); })) continue;
        out.left++;
        if (!out.first) out.first.emplace(secret.begin(), secret.end());
      }
    }
  }
  return out;
}
