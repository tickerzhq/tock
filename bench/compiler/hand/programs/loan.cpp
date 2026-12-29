#include <algorithm>
#include <optional>
#include <string>
#include <unordered_map>

struct In { long debt, percent, pay; std::unordered_map<std::string, long> extra; };
struct Plan { long years, interest, last; };

std::optional<Plan> solve(const In &x) {
  std::unordered_map<long, long> extra;
  long last_extra = 0;
  for (const auto &[text, amount] : x.extra) {
    long year = std::stol(text);
    extra[year] = amount;
    last_extra = std::max(last_extra, year);
  }
  long debt = x.debt;
  Plan plan{};
  while (debt > 0) {
    long before = debt;
    plan.years++;
    long added = (debt * x.percent * 2 + 100) / 200;
    plan.interest += added;
    debt += added;
    auto more = extra.find(plan.years);
    plan.last = std::min(debt, x.pay + (more == extra.end() ? 0 : more->second));
    debt -= plan.last;
    if (debt >= before && last_extra <= plan.years) return std::nullopt;
  }
  return plan;
}
