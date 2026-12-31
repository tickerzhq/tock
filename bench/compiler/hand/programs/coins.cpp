#include <algorithm>
#include <optional>
#include <string>
#include <unordered_map>
#include <vector>

struct In { std::unordered_map<std::string, long> coins; long pay; };
struct Coin { long value, have; };
struct Best { long n; std::vector<long> counts; };
struct Used { long value, count; };

static void search(const std::vector<Coin> &coins, size_t i, long left, long n, std::vector<long> &used, Best &best) {
  if (best.n >= 0 && n >= best.n) return;
  if (left == 0) {
    best.n = n;
    best.counts = used;
    return;
  }
  if (i == coins.size()) return;
  auto [value, have] = coins[i];
  for (long k = std::min(have, left / value); k >= 0; k--) {
    used[i] = k;
    search(coins, i + 1, left - k * value, n + k, used, best);
  }
}

std::optional<std::vector<Used>> solve(const In &x) {
  std::vector<Coin> coins;
  for (const auto &[value, have] : x.coins) coins.push_back({std::stol(value), have});
  std::ranges::sort(coins, std::greater{}, &Coin::value);
  std::vector<long> used(coins.size());
  Best best{-1, {}};
  search(coins, 0, x.pay, 0, used, best);
  if (best.n < 0) return std::nullopt;
  std::vector<Used> out;
  for (size_t i = 0; i < coins.size(); i++)
    if (best.counts[i] > 0) out.push_back({coins[i].value, best.counts[i]});
  return out;
}
