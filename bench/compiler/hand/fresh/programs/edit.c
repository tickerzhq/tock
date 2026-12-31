#include <stdlib.h>
#include <string.h>

typedef struct { const char *a, *b; } In;
typedef long Out;

static long min(long a, long b) { return a < b ? a : b; }

Out solve(const In *x) {
  long n = strlen(x->a), m = strlen(x->b);
  long *row = malloc((m + 1) * sizeof *row), *next = malloc((m + 1) * sizeof *next);
  for (long j = 0; j <= m; j++) row[j] = j;
  for (long i = 0; i < n; i++) {
    next[0] = i + 1;
    for (long j = 0; j < m; j++) {
      long cost = x->a[i] == x->b[j] ? 0 : 1;
      next[j + 1] = min(row[j] + cost, min(row[j + 1], next[j]) + 1);
    }
    long *old = row;
    row = next;
    next = old;
  }
  long out = row[m];
  free(row);
  free(next);
  return out;
}
