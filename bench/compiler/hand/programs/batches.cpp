#include <algorithm>
#include <string>
#include <vector>

struct Move { std::string what; long n, price; };
using In = std::vector<Move>;
struct Lot { long n, price; };
struct Out { long profit, missed; std::vector<Lot> left; };

Out solve(const In &moves) {
  std::vector<Lot> stock;
  size_t head = 0;
  long held = 0, profit = 0, missed = 0;
  for (const auto &m : moves) {
    long left = m.n;
    if (m.what == "buy") {
      stock.push_back({m.n, m.price});
      held += m.n;
    } else if (m.what == "sell") {
      if (held < m.n) {
        missed++;
        continue;
      }
      held -= m.n;
      while (left > 0) {
        Lot &lot = stock[head];
        long take = std::min(left, lot.n);
        profit += take * (m.price - lot.price);
        lot.n -= take;
        left -= take;
        if (lot.n == 0) head++;
      }
    } else {
      while (left > 0 && stock.size() > head) {
        Lot &lot = stock.back();
        long take = std::min(left, lot.n);
        profit -= take * lot.price;
        lot.n -= take;
        left -= take;
        held -= take;
        if (lot.n == 0) stock.pop_back();
      }
    }
  }
  return {profit, missed, {stock.begin() + head, stock.end()}};
}
