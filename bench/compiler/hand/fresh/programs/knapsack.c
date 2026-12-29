#include <stdlib.h>

typedef struct { long weight, value; } Thing;
typedef struct { long room; long n_things; Thing *things; } In;
typedef long Out;

Out solve(const In *x) {
  long *best = calloc(x->room + 1, sizeof *best);
  for (long i = 0; i < x->n_things; i++) {
    Thing t = x->things[i];
    for (long left = x->room; left >= t.weight; left--) {
      long with = best[left - t.weight] + t.value;
      if (with > best[left]) best[left] = with;
    }
  }
  long out = best[x->room];
  free(best);
  return out;
}
