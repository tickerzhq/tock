static class Prog {
  public record Cell(long R, long C);
  public record In(List<string> Rows, Cell Start, Cell Goal);
  record struct Spot(int R, int C, int Moves, bool Wait);

  static readonly (int, int)[] Jumps = [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)];

  public static long Solve(In x) {
    if (x.Start == x.Goal) return 0;
    int h = x.Rows.Count, w = x.Rows[0].Length;
    var seen = new bool[h, w];
    seen[x.Start.R, x.Start.C] = true;
    var queue = new List<Spot> { new((int)x.Start.R, (int)x.Start.C, 0, false) };
    for (int head = 0; head < queue.Count; head++) {
      var s = queue[head];
      if (s.Wait) {
        queue.Add(new(s.R, s.C, s.Moves + 1, false));
        continue;
      }
      foreach (var (dr, dc) in Jumps) {
        int y = s.R + dr, z = s.C + dc;
        if (y < 0 || y >= h || z < 0 || z >= w || seen[y, z]) continue;
        char cell = x.Rows[y][z];
        if (cell == '#') continue;
        if (y == x.Goal.R && z == x.Goal.C) return s.Moves + 1;
        seen[y, z] = true;
        queue.Add(new(y, z, s.Moves + 1, cell == '~'));
      }
    }
    return -1;
  }
}
