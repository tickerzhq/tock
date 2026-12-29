#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

typedef struct { const char *letters; long black, white; } Guess;
typedef struct { const char *colors; long n_guesses; Guess *guesses; } In;
typedef struct { long left; char first[4]; } Out;

static bool fits(const char *letters, const char *secret, const Guess *turn) {
  const char *guess = turn->letters;
  long exact = 0, shared = 0;
  for (int i = 0; i < 3; i++) exact += guess[i] == secret[i];
  if (exact != turn->black) return false;
  for (const char *c = letters; *c; c++) {
    long g = 0, s = 0;
    for (int i = 0; i < 3; i++) {
      g += guess[i] == *c;
      s += secret[i] == *c;
    }
    shared += g < s ? g : s;
  }
  return shared - exact == turn->white;
}

static int by_letter(const void *a, const void *b) { return *(const char *)a - *(const char *)b; }

Out solve(const In *x) {
  char *letters = strdup(x->colors);
  qsort(letters, strlen(letters), 1, by_letter);
  Out out = {0};
  for (const char *a = letters; *a; a++) {
    for (const char *b = letters; *b; b++) {
      for (const char *c = letters; *c; c++) {
        char secret[4] = {*a, *b, *c};
        bool ok = true;
        for (long i = 0; ok && i < x->n_guesses; i++) ok = fits(letters, secret, &x->guesses[i]);
        if (!ok) continue;
        if (out.left++ == 0) memcpy(out.first, secret, 4);
      }
    }
  }
  free(letters);
  return out;
}
