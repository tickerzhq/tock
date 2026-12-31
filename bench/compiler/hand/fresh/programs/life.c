#include <stdlib.h>
#include <string.h>

typedef struct { long n_rows; const char **rows; long steps; } In;
typedef struct { long alive, changes; } Out;

Out solve(const In *x) {
  long h = x->n_rows, w = strlen(x->rows[0]);
  long *now = calloc(h * w, sizeof *now), *next = calloc(h * w, sizeof *next);
  for (long r = 0; r < h; r++)
    for (long c = 0; c < w; c++) now[r * w + c] = x->rows[r][c] == '#';
  Out out = {0, 0};
  for (long step = 0; step < x->steps; step++) {
    for (long y = 0; y < h; y++) {
      for (long z = 0; z < w; z++) {
        long near = 0;
        for (long dy = -1; dy < 2; dy++) {
          for (long dx = -1; dx < 2; dx++) {
            if (dy == 0 && dx == 0) continue;
            long r = y + dy, c = z + dx;
            if (r >= 0 && r < h && c >= 0 && c < w) near += now[r * w + c];
          }
        }
        long alive = near == 3 || (near == 2 && now[y * w + z] == 1);
        if (alive != now[y * w + z]) out.changes++;
        next[y * w + z] = alive;
      }
    }
    long *old = now;
    now = next;
    next = old;
  }
  for (long i = 0; i < h * w; i++) out.alive += now[i];
  free(now);
  free(next);
  return out;
}
