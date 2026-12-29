import java.util.ArrayList;
import java.util.List;

final class Prog {
  record Cell(long r, long c) {}
  record In(List<String> rows, Cell start, Cell goal) {}
  record Spot(int r, int c, int moves, boolean waits) {}

  static final int[][] JUMPS = {{1, 2}, {2, 1}, {-1, 2}, {-2, 1}, {1, -2}, {2, -1}, {-1, -2}, {-2, -1}};

  static long solve(In x) {
    int startR = (int) x.start.r, startC = (int) x.start.c, goalR = (int) x.goal.r, goalC = (int) x.goal.c;
    if (startR == goalR && startC == goalC) return 0;
    int h = x.rows.size(), w = x.rows.get(0).length();
    var seen = new boolean[h][w];
    seen[startR][startC] = true;
    var queue = new ArrayList<Spot>();
    queue.add(new Spot(startR, startC, 0, false));
    for (int head = 0; head < queue.size(); head++) {
      var s = queue.get(head);
      if (s.waits) {
        queue.add(new Spot(s.r, s.c, s.moves + 1, false));
        continue;
      }
      for (var jump : JUMPS) {
        int y = s.r + jump[0], z = s.c + jump[1];
        if (y < 0 || y >= h || z < 0 || z >= w || seen[y][z]) continue;
        char cell = x.rows.get(y).charAt(z);
        if (cell == '#') continue;
        if (y == goalR && z == goalC) return s.moves + 1;
        seen[y][z] = true;
        queue.add(new Spot(y, z, s.moves + 1, cell == '~'));
      }
    }
    return -1;
  }
}
