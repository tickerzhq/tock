#include <stdbool.h>
#include <stdlib.h>

typedef struct { long n; long *items; } In, Out;

Out solve(const In *x) {
  const long *balls = x->items;
  Out totals = {0, malloc(10 * sizeof(long))};
  long i = 0, total = 0;
  for (int frame = 0; frame < 10; frame++) {
    bool strike = i < x->n && balls[i] == 10;
    bool spare = !strike && i + 1 < x->n && balls[i] + balls[i + 1] == 10;
    long n = strike || spare ? 3 : 2;
    if (i + n > x->n) break;
    for (long j = i; j < i + n; j++) total += balls[j];
    totals.items[totals.n++] = total;
    i += strike ? 1 : 2;
  }
  return totals;
}

void release(Out *o) { free(o->items); }
