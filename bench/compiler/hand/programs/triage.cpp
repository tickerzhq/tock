#include <string>
#include <string_view>
#include <vector>

struct Patient { std::string name; long arrives, urgency, needs; };
using In = std::vector<Patient>;
struct Visit { std::string_view name; long at; };

std::vector<Visit> solve(const In &patients) {
  std::vector<char> seen(patients.size());
  std::vector<Visit> visits;
  long now = 0;
  while (visits.size() < patients.size()) {
    long pick = -1, top = 0, next = -1;
    for (size_t i = 0; i < patients.size(); i++) {
      if (seen[i]) continue;
      const Patient &p = patients[i];
      if (p.arrives > now) {
        if (next < 0 || p.arrives < next) next = p.arrives;
        continue;
      }
      long level = p.urgency + (now - p.arrives) / 10;
      if (pick < 0 || level > top || (level == top && p.arrives < patients[pick].arrives)) {
        pick = i;
        top = level;
      }
    }
    if (pick < 0) {
      now = next;
      continue;
    }
    seen[pick] = true;
    visits.push_back({patients[pick].name, now});
    now += patients[pick].needs;
  }
  return visits;
}
