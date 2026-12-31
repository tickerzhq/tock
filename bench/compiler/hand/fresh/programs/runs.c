#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef const char *In;
typedef char *Out;

Out solve(const In *x) {
  const char *s = *x;
  long n = strlen(s), size = 0, i = 0;
  char *out = malloc(n + 1);
  while (i < n) {
    long j = i;
    while (j < n && s[j] == s[i]) j++;
    out[size++] = s[i];
    if (j - i > 1) {
      char digits[20];
      long count = j - i, k = 0;
      while (count > 0) digits[k++] = '0' + count % 10, count /= 10;
      while (k > 0) out[size++] = digits[--k];
    }
    i = j;
  }
  out[size] = 0;
  return out;
}

void release(Out *o) { free(*o); }
