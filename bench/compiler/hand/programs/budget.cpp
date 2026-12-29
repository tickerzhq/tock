#include <algorithm>
#include <optional>
#include <string>
#include <string_view>
#include <unordered_map>
#include <vector>

struct Cost { std::string by; long amount; std::optional<std::vector<std::string>> shared; };
struct In { std::vector<std::string> people; std::vector<Cost> costs; };
struct Payment { std::string_view payer, payee; long cents; };

std::vector<Payment> solve(const In &x) {
  std::unordered_map<std::string_view, long> balance;
  for (const auto &name : x.people) balance[name] = 0;
  for (const auto &cost : x.costs) {
    const auto &shared = cost.shared ? *cost.shared : x.people;
    long n = shared.size(), each = cost.amount / n, extra = cost.amount % n;
    balance[cost.by] += cost.amount;
    for (long i = 0; i < n; i++) balance[shared[i]] -= each + (i < extra);
  }
  std::vector<std::string_view> names(x.people.begin(), x.people.end());
  std::ranges::sort(names);
  std::vector<Payment> payments;
  while (true) {
    std::string_view payer, payee;
    long owes = 0, owed = 0;
    for (auto name : names) {
      long b = balance[name];
      if (b < owes) {
        payer = name;
        owes = b;
      }
      if (b > owed) {
        payee = name;
        owed = b;
      }
    }
    if (owes == 0 || owed == 0) return payments;
    long cents = std::min(-owes, owed);
    balance[payer] = owes + cents;
    balance[payee] = owed - cents;
    payments.push_back({payer, payee, cents});
  }
}
