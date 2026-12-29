#include <string>
#include <vector>

struct Cell { long r, c; };
struct In { std::vector<std::string> rows; Cell start, goal; };
struct Spot { long r, c, moves; bool wait; };

constexpr long JUMPS[8][2] = {{1, 2}, {2, 1}, {-1, 2}, {-2, 1}, {1, -2}, {2, -1}, {-1, -2}, {-2, -1}};

long solve(const In &x) {
  if (x.start.r == x.goal.r && x.start.c == x.goal.c) return 0;
  long h = x.rows.size(), w = x.rows[0].size();
  std::vector<std::vector<char>> seen(h, std::vector<char>(w));
  seen[x.start.r][x.start.c] = true;
  std::vector<Spot> queue{{x.start.r, x.start.c, 0, false}};
  for (size_t head = 0; head < queue.size(); head++) {
    Spot s = queue[head];
    if (s.wait) {
      queue.push_back({s.r, s.c, s.moves + 1, false});
      continue;
    }
    for (auto [dr, dc] : JUMPS) {
      long y = s.r + dr, z = s.c + dc;
      if (y < 0 || y >= h || z < 0 || z >= w || seen[y][z]) continue;
      char cell = x.rows[y][z];
      if (cell == '#') continue;
      if (y == x.goal.r && z == x.goal.c) return s.moves + 1;
      seen[y][z] = true;
      queue.push_back({y, z, s.moves + 1, cell == '~'});
    }
  }
  return -1;
}
