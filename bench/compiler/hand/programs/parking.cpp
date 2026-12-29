#include <algorithm>
#include <string>
#include <string_view>
#include <vector>

struct Event { long at; std::string what, car; };
struct In { long places; std::vector<Event> events; };
struct Out { long earned = 0, refused = 0; std::vector<std::string_view> inside; };
struct Parked { std::string_view car; long since; };

Out solve(const In &x) {
  Out out;
  std::vector<Parked> inside;
  for (const auto &e : x.events) {
    auto i = std::ranges::find(inside, e.car, &Parked::car);
    if (e.what == "in") {
      if (i != inside.end() || std::ssize(inside) >= x.places) out.refused++;
      else inside.push_back({e.car, e.at});
    } else if (i != inside.end()) {
      long stay = e.at - i->since;
      if (stay > 15) out.earned += std::min(12L, 2 * ((stay + 59) / 60));
      inside.erase(i);
    }
  }
  for (const auto &p : inside) out.inside.push_back(p.car);
  return out;
}
