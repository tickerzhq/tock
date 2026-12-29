#include <stdbool.h>
#include <stdlib.h>

typedef struct { const char *name; long arrives, urgency, needs; } Patient;
typedef struct { long n; Patient *items; } In;
typedef struct { const char *name; long at; } Visit;
typedef struct { long n; Visit *items; } Out;

Out solve(const In *x) {
  const Patient *patients = x->items;
  bool *seen = calloc(x->n, sizeof *seen);
  Out visits = {0, malloc(x->n * sizeof(Visit))};
  long now = 0;
  while (visits.n < x->n) {
    long pick = -1, top = 0, next = -1;
    for (long i = 0; i < x->n; i++) {
      if (seen[i]) continue;
      const Patient *p = &patients[i];
      if (p->arrives > now) {
        if (next < 0 || p->arrives < next) next = p->arrives;
        continue;
      }
      long level = p->urgency + (now - p->arrives) / 10;
      if (pick < 0 || level > top || (level == top && p->arrives < patients[pick].arrives)) {
        pick = i;
        top = level;
      }
    }
    if (pick < 0) {
      now = next;
      continue;
    }
    seen[pick] = true;
    visits.items[visits.n++] = (Visit){patients[pick].name, now};
    now += patients[pick].needs;
  }
  free(seen);
  return visits;
}

void release(Out *o) { free(o->items); }
