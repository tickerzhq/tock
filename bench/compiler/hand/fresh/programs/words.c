#include "table.h"

typedef struct { const char *text; long least; } In;
typedef struct { const char *word; long n; } Count;
typedef struct { long n; Count *items; char *text; } Out;

static int by_count(const void *a, const void *b) {
  const Count *p = a, *q = b;
  return p->n != q->n ? (p->n < q->n ? 1 : -1) : strcmp(p->word, q->word);
}

Out solve(const In *x) {
  char *text = strdup(x->text), *at = text;
  Table counts = table_new();
  while (at) {
    char *word = at, *space = strchr(at, ' ');
    long n = space ? space - at : (long)strlen(at);
    if (space) *space = 0;
    at = space ? space + 1 : NULL;
    if (n < x->least) continue;
    long *seen = table_get(&counts, word);
    if (seen) ++*seen;
    else table_set(&counts, word, 1);
  }
  Out out = {0, malloc((counts.used + 1) * sizeof(Count)), text};
  for (size_t i = 0; i < counts.size; i++)
    if (counts.slots[i].key) out.items[out.n++] = (Count){counts.slots[i].key, counts.slots[i].value};
  free(counts.slots);
  qsort(out.items, out.n, sizeof(Count), by_count);
  if (out.n > 3) out.n = 3;
  return out;
}

void release(Out *o) {
  free(o->items);
  free(o->text);
}
