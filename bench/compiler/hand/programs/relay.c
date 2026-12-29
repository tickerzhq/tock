#include <stdbool.h>
#include "table.h"

typedef struct { const char *a, *b; long minutes; } Link;
typedef struct { long n_links; Link *links; const char *start; long n_off; const char **off; } In;
typedef struct { const char *name; long at; } Reached;
typedef struct { long n_times; Reached *times; long n_missed; const char **missed; } Out;

static bool contains(const char **names, long n, const char *name) {
  for (long i = 0; i < n; i++)
    if (strcmp(names[i], name) == 0) return true;
  return false;
}

static bool pass(Table *times, const In *x, const char *from, const char *to, long minutes) {
  const long *at = table_get(times, from);
  if (!at || (strcmp(from, x->start) != 0 && contains(x->off, x->n_off, from))) return false;
  const long *known = table_get(times, to);
  if (known && *known <= *at + minutes) return false;
  table_set(times, to, *at + minutes);
  return true;
}

static int by_time(const void *a, const void *b) {
  const Reached *p = a, *q = b;
  return p->at != q->at ? (p->at < q->at ? -1 : 1) : strcmp(p->name, q->name);
}

static int by_name(const void *a, const void *b) { return strcmp(*(const char **)a, *(const char **)b); }

Out solve(const In *x) {
  Table times = table_new();
  table_set(&times, x->start, 0);
  for (bool changed = true; changed;) {
    changed = false;
    for (long i = 0; i < x->n_links; i++) {
      const Link *l = &x->links[i];
      if (pass(&times, x, l->a, l->b, l->minutes)) changed = true;
      if (pass(&times, x, l->b, l->a, l->minutes)) changed = true;
    }
  }
  Out out = {0, malloc(times.used * sizeof(Reached)), 0, malloc(2 * x->n_links * sizeof(char *))};
  for (long i = 0; i < x->n_links; i++) {
    const char *names[] = {x->links[i].a, x->links[i].b};
    for (int j = 0; j < 2; j++)
      if (!table_get(&times, names[j]) && !contains(out.missed, out.n_missed, names[j])) out.missed[out.n_missed++] = names[j];
  }
  for (size_t i = 0; i < times.size; i++)
    if (times.slots[i].key) out.times[out.n_times++] = (Reached){times.slots[i].key, times.slots[i].value};
  free(times.slots);
  qsort(out.times, out.n_times, sizeof(Reached), by_time);
  qsort(out.missed, out.n_missed, sizeof(char *), by_name);
  return out;
}

void release(Out *o) {
  free(o->times);
  free(o->missed);
}
