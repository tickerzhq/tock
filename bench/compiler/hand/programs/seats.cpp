#include <algorithm>
#include <string>
#include <string_view>
#include <unordered_map>
#include <vector>

struct In { long seats; std::unordered_map<std::string, long> votes; long bar; };
struct Party { std::string_view name; long votes, seats; };
struct Won { std::string_view name; long seats; };

std::vector<Won> solve(const In &x) {
  long all = 0;
  for (const auto &[name, n] : x.votes) all += n;
  std::vector<Party> parties;
  for (const auto &[name, n] : x.votes)
    if (n * 100 >= x.bar * all) parties.push_back({name, n, 0});
  if (parties.empty()) return {};
  std::ranges::sort(parties, {}, &Party::name);
  for (long i = 0; i < x.seats; i++) {
    Party *best = &parties[0];
    for (size_t j = 1; j < parties.size(); j++) {
      Party &p = parties[j];
      long l = p.votes * (best->seats + 1), r = best->votes * (p.seats + 1);
      if (l > r || (l == r && p.votes > best->votes)) best = &p;
    }
    best->seats++;
  }
  std::vector<Won> out;
  for (const auto &p : parties)
    if (p.seats > 0) out.push_back({p.name, p.seats});
  std::ranges::sort(out, [](const Won &a, const Won &b) { return a.seats != b.seats ? a.seats > b.seats : a.name < b.name; });
  return out;
}
