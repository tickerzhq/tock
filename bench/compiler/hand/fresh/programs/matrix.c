#include <stdlib.h>
#include <string.h>

typedef struct { long n, m, power; long n_cells; long *cells; } In;
typedef struct { long n; long *items; } Out;

static long *times(const long *a, const long *b, long n, long m) {
  long *out = malloc(n * n * sizeof *out);
  for (long i = 0; i < n; i++) {
    for (long j = 0; j < n; j++) {
      long sum = 0;
      for (long k = 0; k < n; k++) sum += a[i * n + k] * b[k * n + j];
      out[i * n + j] = sum % m;
    }
  }
  return out;
}

Out solve(const In *x) {
  long n = x->n, bytes = n * n * sizeof(long);
  long *base = malloc(bytes), *out = malloc(bytes);
  memcpy(base, x->cells, bytes);
  for (long i = 0; i < n; i++)
    for (long j = 0; j < n; j++) out[i * n + j] = i == j;
  for (long power = x->power; power > 0; power /= 2) {
    if (power % 2 == 1) {
      long *next = times(out, base, n, x->m);
      free(out);
      out = next;
    }
    long *next = times(base, base, n, x->m);
    free(base);
    base = next;
  }
  free(base);
  return (Out){n * n, out};
}

void release(Out *o) { free(o->items); }
