// main <in.txt> <repeats> <untimed repeats>, writes out.txt: the nanoseconds, then every answer. Making the inputs is not timed.
#include "prog.c"
#include <stdio.h>
#include <string.h>
#include <time.h>

static char *cur, *pool;
static char *text(void) { char *s = cur; cur = strchr(cur, '\n'); *cur++ = 0; return s; }
static long num(void) { return atol(text()); }
static void *get(size_t n) { void *p = pool; pool += (n + 15) / 16 * 16; return p; }
/*GLUE*/
static long now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000000000L + t.tv_nsec; }

int main(int argc, char **argv) {
  FILE *f = fopen(argv[1], "rb");
  char *whole = malloc(1 << 24), *copy = malloc(1 << 24), *room = malloc(1 << 26);
  size_t size = fread(whole, 1, 1 << 24, f);
  fclose(f);
  long reps = atol(argv[2]), warm = atol(argv[3]), ns = 0;
  for (long k = -1; k < reps + warm; k++) {
    memcpy(copy, whole, size);
    cur = copy, pool = room;
    long n = num();
    In *xs = get(n * sizeof *xs);
    for (long i = 0; i < n; i++) read_in(&xs[i]);
    if (k < 0) {
      f = fopen("rows.txt", "wb");
      fprintf(f, "%ld\n", n);
      for (long i = 0; i < n; i++) { Out o = solve(&xs[i]); write_out(f, &o); RELEASE(&o); }
      fclose(f);
      continue;
    }
    long t = now();
    for (long i = 0; i < n; i++) { Out o = solve(&xs[i]); __asm__ volatile("" : : "r"(&o) : "memory"); RELEASE(&o); }
    if (k >= warm) ns += now() - t;
  }
  f = fopen("ns.txt", "wb");
  fprintf(f, "%ld\n", ns);
  fclose(f);
}
