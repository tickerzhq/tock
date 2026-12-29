type Input = { rows: string[]; from: [number, number]; to: [number, number] };

const JUMPS = [[1, 2], [2, 1], [-1, 2], [-2, 1], [1, -2], [2, -1], [-1, -2], [-2, -1]];

export function solve({ rows, from, to }: Input) {
  const [toR, toC] = to;
  if (from[0] === toR && from[1] === toC) return 0;
  const h = rows.length;
  const w = rows[0].length;
  const seen = Array.from({ length: h }, () => new Array<boolean>(w).fill(false));
  seen[from[0]][from[1]] = true;
  const queue: [number, number, number, boolean][] = [[from[0], from[1], 0, false]];
  for (let head = 0; head < queue.length; head++) {
    const [r, c, moves, wait] = queue[head];
    if (wait) {
      queue.push([r, c, moves + 1, false]);
      continue;
    }
    for (const [dr, dc] of JUMPS) {
      const y = r + dr;
      const x = c + dc;
      if (y < 0 || y >= h || x < 0 || x >= w || seen[y][x]) continue;
      const cell = rows[y][x];
      if (cell === "#") continue;
      if (y === toR && x === toC) return moves + 1;
      seen[y][x] = true;
      queue.push([y, x, moves + 1, cell === "~"]);
    }
  }
  return -1;
}
