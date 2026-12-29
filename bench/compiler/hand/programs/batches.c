#include <stdlib.h>
#include <string.h>

typedef struct { const char *what; long n, price; } Move;
typedef struct { long n; Move *items; } In;
typedef struct { long n, price; } Lot;
typedef struct { long profit, missed; long n_left; Lot *left; } Out;

static long min(long a, long b) { return a < b ? a : b; }

Out solve(const In *x) {
  Lot *stock = malloc(x->n * sizeof *stock);
  long size = 0, head = 0, held = 0, profit = 0, missed = 0;
  for (long k = 0; k < x->n; k++) {
    const Move *m = &x->items[k];
    long left = m->n;
    if (strcmp(m->what, "buy") == 0) {
      stock[size++] = (Lot){m->n, m->price};
      held += m->n;
    } else if (strcmp(m->what, "sell") == 0) {
      if (held < m->n) {
        missed++;
        continue;
      }
      held -= m->n;
      while (left > 0) {
        Lot *lot = &stock[head];
        long take = min(left, lot->n);
        profit += take * (m->price - lot->price);
        lot->n -= take;
        left -= take;
        if (lot->n == 0) head++;
      }
    } else {
      while (left > 0 && size > head) {
        Lot *lot = &stock[size - 1];
        long take = min(left, lot->n);
        profit -= take * lot->price;
        lot->n -= take;
        left -= take;
        held -= take;
        if (lot->n == 0) size--;
      }
    }
  }
  Out out = {profit, missed, size - head, malloc((size - head) * sizeof(Lot))};
  memcpy(out.left, stock + head, out.n_left * sizeof(Lot));
  free(stock);
  return out;
}

void release(Out *o) { free(o->left); }
