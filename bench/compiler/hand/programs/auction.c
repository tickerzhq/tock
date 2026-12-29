#include <stdbool.h>
#include "table.h"

typedef struct { const char *who; long amount; } Bid;
typedef struct { long reserve; long n_bids; Bid *bids; } In;
typedef struct { bool ok; const char *winner; long pays; } Out;

Out solve(const In *x) {
  Table last = table_new();
  for (long i = 0; i < x->n_bids; i++) table_set(&last, x->bids[i].who, i);
  const Bid *best = NULL;
  long second = x->reserve;
  for (long i = 0; i < x->n_bids; i++) {
    const Bid *b = &x->bids[i];
    if (b->amount < x->reserve || *table_get(&last, b->who) != i) continue;
    if (!best) {
      best = b;
    } else if (b->amount > best->amount) {
      second = best->amount;
      best = b;
    } else if (b->amount > second) {
      second = b->amount;
    }
  }
  free(last.slots);
  return best ? (Out){true, best->who, second} : (Out){0};
}
