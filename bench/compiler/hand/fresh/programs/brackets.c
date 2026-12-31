#include <stdlib.h>
#include <string.h>

typedef const char *In;
typedef struct { long bad, deepest; } Out;

Out solve(const In *x) {
  const char *s = *x;
  long n = strlen(s), size = 0, deepest = 0;
  char *open = malloc(n + 1);
  for (long i = 0; i < n; i++) {
    char c = s[i];
    if (c == '(' || c == '[' || c == '{') {
      open[size++] = c;
      if (size > deepest) deepest = size;
    } else if (c == ')' || c == ']' || c == '}') {
      char want = c == ')' ? '(' : c == ']' ? '[' : '{';
      if (size == 0 || open[size - 1] != want) {
        free(open);
        return (Out){i, deepest};
      }
      size--;
    }
  }
  free(open);
  return (Out){size > 0 ? n : -1, deepest};
}
