#include <algorithm>
#include <optional>
#include <string>
#include <string_view>
#include <unordered_map>
#include <vector>

struct Bid { std::string who; long amount; };
struct In { long reserve; std::vector<Bid> bids; };
struct Sale { std::string_view winner; long pays; };

std::optional<Sale> solve(const In &x) {
  std::unordered_map<std::string_view, size_t> last;
  for (size_t i = 0; i < x.bids.size(); i++) last[x.bids[i].who] = i;
  const Bid *best = nullptr;
  long second = x.reserve;
  for (size_t i = 0; i < x.bids.size(); i++) {
    const Bid &b = x.bids[i];
    if (b.amount < x.reserve || last[b.who] != i) continue;
    if (!best) {
      best = &b;
    } else if (b.amount > best->amount) {
      second = best->amount;
      best = &b;
    } else {
      second = std::max(second, b.amount);
    }
  }
  if (!best) return std::nullopt;
  return Sale{best->who, second};
}
