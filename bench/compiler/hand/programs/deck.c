#include <stdlib.h>
#include <string.h>

typedef struct { long n_cards; long *cards; long n_steps; const char **steps; } In;
typedef struct { long n; long *items; } Out;

Out solve(const In *x) {
  long size = x->n_cards, bytes = size * sizeof(long);
  long *cards = malloc(bytes), *out = malloc(bytes);
  memcpy(cards, x->cards, bytes);
  for (long k = 0; k < x->n_steps; k++) {
    const char *step = x->steps[k];
    long n = 0;
    if (strncmp(step, "cut ", 4) == 0) {
      long cut = atol(step + 4), at = cut < 0 ? size + cut : cut;
      memcpy(out, cards + at, (size - at) * sizeof(long));
      memcpy(out + size - at, cards, at * sizeof(long));
    } else if (strncmp(step, "deal ", 5) == 0) {
      long deal = atol(step + 5);
      for (long pile = 0; pile < deal && pile < size; pile++)
        for (long i = pile + (size - 1 - pile) / deal * deal; i >= 0; i -= deal) out[n++] = cards[i];
    } else if (strcmp(step, "flip") == 0) {
      for (long i = 0; i < size; i++) out[i] = cards[size - 1 - i];
    } else if (strcmp(step, "burn") == 0) {
      if (size > 0) memcpy(out, cards + 1, --size * sizeof(long));
    } else {
      long half = (size + 1) / 2;
      for (long i = 0; i < half; i++) {
        out[n++] = cards[i];
        if (half + i < size) out[n++] = cards[half + i];
      }
    }
    long *old = cards;
    cards = out;
    out = old;
  }
  free(out);
  return (Out){size, cards};
}

void release(Out *o) { free(o->items); }
