#include <stdbool.h>
#include <stdlib.h>

typedef long In;
typedef struct { long n; long *items; } Out;

Out solve(const In *x) {
  long n = *x;
  Out out = {0, malloc((n + 1) * sizeof(long))};
  bool *crossed = calloc(n + 1, sizeof *crossed);
  for (long i = 2; i <= n; i++) {
    if (crossed[i]) continue;
    out.items[out.n++] = i;
    for (long j = i * i; j <= n; j += i) crossed[j] = true;
  }
  free(crossed);
  return out;
}

void release(Out *o) { free(o->items); }
