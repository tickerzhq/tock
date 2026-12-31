#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

typedef struct { long r, c; } Cell;
typedef struct { long n_rows; const char **rows; Cell start, goal; } In;
typedef long Out;
typedef struct { long r, c, moves; bool wait; } Spot;

static const long JUMPS[8][2] = {{1, 2}, {2, 1}, {-1, 2}, {-2, 1}, {1, -2}, {2, -1}, {-1, -2}, {-2, -1}};

Out solve(const In *x) {
  if (x->start.r == x->goal.r && x->start.c == x->goal.c) return 0;
  long h = x->n_rows, w = strlen(x->rows[0]), head = 0, size = 0;
  bool *seen = calloc(h * w, sizeof *seen);
  Spot *queue = malloc(2 * h * w * sizeof *queue);
  seen[x->start.r * w + x->start.c] = true;
  queue[size++] = (Spot){x->start.r, x->start.c, 0, false};
  long answer = -1;
  while (answer < 0 && head < size) {
    Spot s = queue[head++];
    if (s.wait) {
      queue[size++] = (Spot){s.r, s.c, s.moves + 1, false};
      continue;
    }
    for (int k = 0; k < 8; k++) {
      long y = s.r + JUMPS[k][0], z = s.c + JUMPS[k][1];
      if (y < 0 || y >= h || z < 0 || z >= w || seen[y * w + z]) continue;
      char cell = x->rows[y][z];
      if (cell == '#') continue;
      if (y == x->goal.r && z == x->goal.c) {
        answer = s.moves + 1;
        break;
      }
      seen[y * w + z] = true;
      queue[size++] = (Spot){y, z, s.moves + 1, cell == '~'};
    }
  }
  free(seen);
  free(queue);
  return answer;
}
