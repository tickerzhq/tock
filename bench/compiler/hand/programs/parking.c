#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

typedef struct { long at; const char *what, *car; } Event;
typedef struct { long places; long n_events; Event *events; } In;
typedef struct { long earned, refused; long n_inside; const char **inside; } Out;
typedef struct { const char *car; long since; } Parked;

Out solve(const In *x) {
  Parked *inside = malloc(x->places * sizeof *inside);
  long n = 0, earned = 0, refused = 0;
  for (long k = 0; k < x->n_events; k++) {
    const Event *e = &x->events[k];
    long i = 0;
    while (i < n && strcmp(inside[i].car, e->car) != 0) i++;
    if (strcmp(e->what, "in") == 0) {
      if (i < n || n >= x->places) refused++;
      else inside[n++] = (Parked){e->car, e->at};
    } else if (i < n) {
      long stay = e->at - inside[i].since;
      if (stay > 15) {
        long price = 2 * ((stay + 59) / 60);
        earned += price < 12 ? price : 12;
      }
      n--;
      memmove(&inside[i], &inside[i + 1], (n - i) * sizeof *inside);
    }
  }
  Out out = {earned, refused, n, malloc(n * sizeof *out.inside)};
  for (long i = 0; i < n; i++) out.inside[i] = inside[i].car;
  free(inside);
  return out;
}

void release(Out *o) { free(o->inside); }
