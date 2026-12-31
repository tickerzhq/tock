#include <stdlib.h>

typedef struct { long from, to; } In;
typedef struct { long start, steps; } Out;

Out solve(const In *x) {
  long best = 0, longest = 0;
  for (long start = x->from; start <= x->to; start++) {
    long n = start, steps = 0;
    while (n != 1) {
      n = n % 2 == 0 ? n / 2 : 3 * n + 1;
      steps++;
    }
    if (steps > longest) {
      longest = steps;
      best = start;
    }
  }
  return (Out){best, longest};
}
