#include <vector>

using In = std::vector<long>;

std::vector<long> solve(const In &balls) {
  std::vector<long> totals;
  size_t i = 0;
  long total = 0;
  for (int frame = 0; frame < 10; frame++) {
    bool strike = i < balls.size() && balls[i] == 10;
    bool spare = !strike && i + 1 < balls.size() && balls[i] + balls[i + 1] == 10;
    size_t n = strike || spare ? 3 : 2;
    if (i + n > balls.size()) break;
    for (size_t j = i; j < i + n; j++) total += balls[j];
    totals.push_back(total);
    i += strike ? 1 : 2;
  }
  return totals;
}
