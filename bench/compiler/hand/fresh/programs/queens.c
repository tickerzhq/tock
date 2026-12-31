#include <stdbool.h>
#include <stdlib.h>

typedef long In, Out;

static long place(long n, long row, bool *cols, bool *up, bool *down) {
  if (row == n) return 1;
  long found = 0;
  for (long c = 0; c < n; c++) {
    if (cols[c] || up[row + c] || down[row - c + n]) continue;
    cols[c] = up[row + c] = down[row - c + n] = true;
    found += place(n, row + 1, cols, up, down);
    cols[c] = up[row + c] = down[row - c + n] = false;
  }
  return found;
}

Out solve(const In *x) {
  long n = *x;
  bool *cols = calloc(2 * n + 1, 1), *up = calloc(2 * n + 1, 1), *down = calloc(2 * n + 1, 1);
  long out = place(n, 0, cols, up, down);
  free(cols);
  free(up);
  free(down);
  return out;
}
