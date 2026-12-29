#include <stdio.h>
#include <stdlib.h>
int main(int argc, char **argv) {
  long n = atol(argv[1]);
  volatile long i = 0;
  while (n == 0) i++;
  printf("%ld\n", n + 1);
}
