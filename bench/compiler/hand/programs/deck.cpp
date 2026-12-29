#include <algorithm>
#include <charconv>
#include <string>
#include <string_view>
#include <vector>

struct In { std::vector<long> cards; std::vector<std::string> steps; };

static long number(std::string_view text) {
  long n = 0;
  std::from_chars(text.data(), text.data() + text.size(), n);
  return n;
}

std::vector<long> solve(const In &x) {
  std::vector<long> cards = x.cards;
  for (std::string_view step : x.steps) {
    long size = cards.size();
    if (step.starts_with("cut ")) {
      long n = number(step.substr(4));
      std::ranges::rotate(cards, cards.begin() + (n < 0 ? size + n : n));
    } else if (step.starts_with("deal ")) {
      long n = number(step.substr(5));
      std::vector<long> out;
      for (long pile = 0; pile < std::min(n, size); pile++)
        for (long i = pile + (size - 1 - pile) / n * n; i >= 0; i -= n) out.push_back(cards[i]);
      cards = std::move(out);
    } else if (step == "flip") {
      std::ranges::reverse(cards);
    } else if (step == "burn") {
      if (size > 0) cards.erase(cards.begin());
    } else {
      long half = (size + 1) / 2;
      std::vector<long> out;
      for (long i = 0; i < half; i++) {
        out.push_back(cards[i]);
        if (half + i < size) out.push_back(cards[half + i]);
      }
      cards = std::move(out);
    }
  }
  return cards;
}
