#include "table.h"

typedef struct { long seats; long n_votes; Entry *votes; long bar; } In;
typedef struct { const char *name; long votes, seats; } Party;
typedef struct { const char *name; long seats; } Won;
typedef struct { long n; Won *items; } Out;

static int by_name(const void *a, const void *b) {
  return strcmp(((const Party *)a)->name, ((const Party *)b)->name);
}

static int by_seats(const void *a, const void *b) {
  const Won *p = a, *q = b;
  return p->seats != q->seats ? (p->seats < q->seats ? 1 : -1) : strcmp(p->name, q->name);
}

Out solve(const In *x) {
  long all = 0, n = 0;
  for (long i = 0; i < x->n_votes; i++) all += x->votes[i].value;
  Party *parties = malloc(x->n_votes * sizeof *parties);
  for (long i = 0; i < x->n_votes; i++)
    if (x->votes[i].value * 100 >= x->bar * all) parties[n++] = (Party){x->votes[i].key, x->votes[i].value, 0};
  if (n == 0) {
    free(parties);
    return (Out){0};
  }
  qsort(parties, n, sizeof *parties, by_name);
  for (long i = 0; i < x->seats; i++) {
    Party *best = &parties[0];
    for (long j = 1; j < n; j++) {
      Party *p = &parties[j];
      long l = p->votes * (best->seats + 1), r = best->votes * (p->seats + 1);
      if (l > r || (l == r && p->votes > best->votes)) best = p;
    }
    best->seats++;
  }
  Out out = {0, malloc(n * sizeof(Won))};
  for (long i = 0; i < n; i++)
    if (parties[i].seats > 0) out.items[out.n++] = (Won){parties[i].name, parties[i].seats};
  free(parties);
  qsort(out.items, out.n, sizeof(Won), by_seats);
  return out;
}

void release(Out *o) { free(o->items); }
