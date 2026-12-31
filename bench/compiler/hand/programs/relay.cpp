#include <algorithm>
#include <string>
#include <string_view>
#include <unordered_map>
#include <vector>

struct Link { std::string a, b; long minutes; };
struct In { std::vector<Link> links; std::string start; std::vector<std::string> off; };
struct Reached { std::string_view name; long at; };
struct Out { std::vector<Reached> times; std::vector<std::string_view> missed; };
using Times = std::unordered_map<std::string_view, long>;

static bool pass(Times &times, const In &x, std::string_view from, std::string_view to, long minutes) {
  auto at = times.find(from);
  if (at == times.end() || (from != x.start && std::ranges::contains(x.off, from))) return false;
  long reaches = at->second + minutes;
  auto [known, fresh] = times.try_emplace(to, reaches);
  if (!fresh && known->second <= reaches) return false;
  known->second = reaches;
  return true;
}

Out solve(const In &x) {
  Times times{{x.start, 0}};
  for (bool changed = true; changed;) {
    changed = false;
    for (const auto &l : x.links) {
      if (pass(times, x, l.a, l.b, l.minutes)) changed = true;
      if (pass(times, x, l.b, l.a, l.minutes)) changed = true;
    }
  }
  Out out;
  for (const auto &l : x.links)
    for (std::string_view name : {std::string_view(l.a), std::string_view(l.b)})
      if (!times.contains(name) && !std::ranges::contains(out.missed, name)) out.missed.push_back(name);
  for (const auto &[name, at] : times) out.times.push_back({name, at});
  std::ranges::sort(out.times, [](const Reached &p, const Reached &q) { return p.at != q.at ? p.at < q.at : p.name < q.name; });
  std::ranges::sort(out.missed);
  return out;
}
