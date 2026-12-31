#include <stdbool.h>
#include <stdlib.h>

typedef struct { const char *key; long value; } Entry;
typedef struct { long debt, percent, pay; long n_extra; Entry *extra; } In;
typedef struct { bool ok; long years, interest, last; } Out;
typedef struct { long year, amount; } Slot;

static Slot *slot(Slot *slots, size_t size, long year) {
  size_t i = (size_t)year * 11400714819323198485u >> 32 & (size - 1);
  while (slots[i].year && slots[i].year != year) i = (i + 1) & (size - 1);
  return &slots[i];
}

Out solve(const In *x) {
  size_t size = 8;
  while (3 * size < 4 * (size_t)x->n_extra + 4) size *= 2;
  Slot *extra = calloc(size, sizeof *extra);
  long last_extra = 0;
  for (long i = 0; i < x->n_extra; i++) {
    long year = atol(x->extra[i].key);
    *slot(extra, size, year) = (Slot){year, x->extra[i].value};
    if (year > last_extra) last_extra = year;
  }
  long debt = x->debt, years = 0, interest = 0, last = 0;
  bool ok = true;
  while (debt > 0) {
    long before = debt;
    years++;
    long added = (debt * x->percent * 2 + 100) / 200;
    interest += added;
    debt += added;
    long pay = x->pay + slot(extra, size, years)->amount;
    last = pay < debt ? pay : debt;
    debt -= last;
    if (debt >= before && last_extra <= years) {
      ok = false;
      break;
    }
  }
  free(extra);
  return (Out){ok, years, interest, last};
}
