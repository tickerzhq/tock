#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

typedef struct { const char *key; long value; } Entry;
typedef struct { long n_coins; Entry *coins; long pay; } In;
typedef struct { long value, have; } Coin;
typedef struct { long n; long *counts; } Best;
typedef struct { long value, count; } Used;
typedef struct { bool ok; long n; Used *items; } Out;

static void search(const Coin *coins, long size, long i, long left, long n, long *used, Best *best) {
  if (best->n >= 0 && n >= best->n) return;
  if (left == 0) {
    best->n = n;
    memcpy(best->counts, used, size * sizeof *used);
    return;
  }
  if (i == size) return;
  Coin c = coins[i];
  long most = left / c.value < c.have ? left / c.value : c.have;
  for (long k = most; k >= 0; k--) {
    used[i] = k;
    search(coins, size, i + 1, left - k * c.value, n + k, used, best);
  }
}

static int by_value(const void *a, const void *b) {
  long p = ((const Coin *)a)->value, q = ((const Coin *)b)->value;
  return (p < q) - (p > q);
}

Out solve(const In *x) {
  long size = x->n_coins;
  Coin *coins = malloc(size * sizeof *coins);
  for (long i = 0; i < size; i++) coins[i] = (Coin){atol(x->coins[i].key), x->coins[i].value};
  qsort(coins, size, sizeof *coins, by_value);
  long *used = calloc(size, sizeof *used);
  Best best = {-1, malloc(size * sizeof(long))};
  search(coins, size, 0, x->pay, 0, used, &best);
  Out out = {0};
  if (best.n >= 0) {
    out = (Out){true, 0, malloc(size * sizeof(Used))};
    for (long i = 0; i < size; i++)
      if (best.counts[i] > 0) out.items[out.n++] = (Used){coins[i].value, best.counts[i]};
  }
  free(coins);
  free(used);
  free(best.counts);
  return out;
}

void release(Out *o) { free(o->items); }
