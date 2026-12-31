// SPDX-License-Identifier: Apache-2.0
// certify.py in C, for certificates of tens of gigabytes. Not trusted: the checker reads what this writes and proves
// what it accepts.
//
//     cc -O2 -o out/fast fast.c
//     out/fast cert T rows.txt     the certificate for the distance checker, byte for byte what certify.py writes
//     out/fast pairs T rows.txt    every two Paulis of weight at most T with one syndrome, `places places` a line,
//                                  places as in certify_big.py (`5X,17Y`); nothing if every syndrome is its own
//
// rows.txt holds one row a line as a Pauli string, at most 256 qubits and 256 rows. Every Pauli of weight at most T
// is held in memory with its syndrome (40 bytes each: 46 million at 256 qubits and T = 3) and sorted by syndrome,
// row 0 the highest bit, as certify.py sorts.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct { uint64_t s[4]; uint64_t p; } entry;  // p: up to 3 places of 8 bits and letters of 2 bits
static int n, m, t;
static char rows[256][258];
static uint64_t part[256][4][4];  // qubit, letter (1 X, 2 Z, 3 Y), syndrome words

static int cmp(const void *a, const void *b) {
  const entry *x = a, *y = b;
  for (int i = 0; i < 4; i++)
    if (x->s[i] != y->s[i]) return x->s[i] < y->s[i] ? -1 : 1;
  return 0;
}

static void set(uint64_t *s, int r) { s[r / 64] |= 1ULL << (63 - r % 64); }
static int bit(const uint64_t *s, int r) { return s[r / 64] >> (63 - r % 64) & 1; }

static void places(FILE *out, uint64_t p) {
  int w = p >> 60;
  for (int j = 0; j < w; j++)
    fprintf(out, "%s%d%c", j ? "," : "", (int)(p >> (8 * j) & 255), "?XZY"[p >> (24 + 2 * j) & 3]);
}

int main(int argc, char **argv) {
  if (argc != 4) return 2;
  t = atoi(argv[2]);
  if (t < 0 || t > 3) return 2;
  FILE *f = fopen(argv[3], "r");
  if (!f) return 2;
  char line[1024];
  while (fgets(line, sizeof line, f)) {
    int len = strcspn(line, "\r\n");
    if (!len) continue;
    if (m == 256 || len > 256 || (n && len != n)) return 2;
    n = len;
    memcpy(rows[m++], line, len);
  }
  if (!m) return 2;
  // The syndrome of X on qubit i has bit r when row r holds Z or Y there; of Z, when it holds X or Y.
  for (int i = 0; i < n; i++)
    for (int r = 0; r < m; r++) {
      char c = rows[r][i];
      if (c == 'Z' || c == 'Y') set(part[i][1], r);
      if (c == 'X' || c == 'Y') set(part[i][2], r);
    }
  for (int i = 0; i < n; i++)
    for (int w = 0; w < 4; w++) part[i][3][w] = part[i][1][w] ^ part[i][2][w];
  uint64_t count = 1, c3 = 1;
  for (int w = 1; w <= t; w++) { c3 = c3 * (n - w + 1) / w * 3; count += c3; }
  entry *e = malloc(count * sizeof(entry));
  if (!e) return 3;
  uint64_t k = 0;
  memset(&e[k++], 0, sizeof(entry));
  // Paulis by weight, then places, then letters X, Y, Z: the order certify.paulis yields, so that equal
  // syndromes, if any, keep the same relative order after a stable sort. qsort is not stable; ties only matter for
  // `pairs`, which prints them all.
  static const int letter[3] = {1, 3, 2};  // X, Y, Z
  for (int a = 0; a < n && t >= 1; a++)
    for (int la = 0; la < 3; la++) {
      entry x = {{0}, 0};
      for (int w = 0; w < 4; w++) x.s[w] = part[a][letter[la]][w];
      x.p = 1ULL << 60 | (uint64_t)a | (uint64_t)letter[la] << 24;
      e[k++] = x;
      for (int b = a + 1; b < n && t >= 2; b++)
        for (int lb = 0; lb < 3; lb++) {
          entry y = x;
          for (int w = 0; w < 4; w++) y.s[w] ^= part[b][letter[lb]][w];
          y.p = 2ULL << 60 | (uint64_t)a | (uint64_t)b << 8 | (uint64_t)letter[la] << 24 | (uint64_t)letter[lb] << 26;
          e[k++] = y;
          for (int c = b + 1; c < n && t >= 3; c++)
            for (int lc = 0; lc < 3; lc++) {
              entry z = y;
              for (int w = 0; w < 4; w++) z.s[w] ^= part[c][letter[lc]][w];
              z.p = 3ULL << 60 | (y.p & 0x0FFFFFFFFFFFFFFFULL) | (uint64_t)c << 16 | (uint64_t)letter[lc] << 28;
              e[k++] = z;
            }
        }
    }
  if (k != count) return 4;
  qsort(e, count, sizeof(entry), cmp);
  FILE *out = stdout;
  static char buf[1 << 20];
  setvbuf(out, buf, _IOFBF, sizeof buf);
  if (!strcmp(argv[1], "pairs")) {
    for (uint64_t i = 0; i + 1 < count;) {
      uint64_t j = i + 1;
      while (j < count && !cmp(&e[i], &e[j])) j++;
      for (uint64_t q = i + 1; q < j; q++) {
        places(out, e[i].p);
        fputc(' ', out);
        places(out, e[q].p);
        fputc('\n', out);
      }
      i = j;
    }
    return 0;
  }
  if (strcmp(argv[1], "cert")) return 2;
  fprintf(out, "%d %d %d\n", n, m, t);
  for (int i = 0; i < n; i++) {
    for (int r = 0; r < m; r++) fputc('0' + bit(part[i][1], r), out);
    fputc(' ', out);
    for (int r = 0; r < m; r++) fputc('0' + bit(part[i][2], r), out);
    fputc('\n', out);
  }
  char p[257];
  for (uint64_t i = 0; i < count; i++) {
    memset(p, 'I', n);
    p[n] = 0;
    int w = e[i].p >> 60;
    for (int j = 0; j < w; j++) p[e[i].p >> (8 * j) & 255] = "?XZY"[e[i].p >> (24 + 2 * j) & 3];
    fputs(p, out);
    fputc(' ', out);
    for (int r = 0; r < m; r++) fputc('0' + bit(e[i].s, r), out);
    fputc('\n', out);
  }
  fprintf(out, "%llu\n", (unsigned long long)count);
  return 0;
}
