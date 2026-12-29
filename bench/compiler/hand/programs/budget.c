#include "table.h"

typedef struct { const char *by; long amount; long n_shared; const char **shared; } Cost;
typedef struct { long n_people; const char **people; long n_costs; Cost *costs; } In;
typedef struct { const char *payer, *payee; long cents; } Payment;
typedef struct { long n; Payment *items; } Out;

static int by_name(const void *a, const void *b) { return strcmp(*(const char **)a, *(const char **)b); }

Out solve(const In *x) {
  Table balance = table_new();
  for (long i = 0; i < x->n_people; i++) table_set(&balance, x->people[i], 0);
  for (long k = 0; k < x->n_costs; k++) {
    const Cost *cost = &x->costs[k];
    const char **shared = cost->shared ? cost->shared : x->people;
    long n = cost->shared ? cost->n_shared : x->n_people;
    long each = cost->amount / n, extra = cost->amount % n;
    *table_get(&balance, cost->by) += cost->amount;
    for (long i = 0; i < n; i++) *table_get(&balance, shared[i]) -= each + (i < extra);
  }
  const char **names = malloc(x->n_people * sizeof *names);
  memcpy(names, x->people, x->n_people * sizeof *names);
  qsort(names, x->n_people, sizeof *names, by_name);
  Out payments = {0, malloc(x->n_people * sizeof(Payment))};
  while (1) {
    const char *payer = NULL, *payee = NULL;
    long owes = 0, owed = 0;
    for (long i = 0; i < x->n_people; i++) {
      long b = *table_get(&balance, names[i]);
      if (b < owes) {
        payer = names[i];
        owes = b;
      }
      if (b > owed) {
        payee = names[i];
        owed = b;
      }
    }
    if (!payer || !payee) break;
    long cents = -owes < owed ? -owes : owed;
    table_set(&balance, payer, owes + cents);
    table_set(&balance, payee, owed - cents);
    payments.items[payments.n++] = (Payment){payer, payee, cents};
  }
  free(names);
  free(balance.slots);
  return payments;
}

void release(Out *o) { free(o->items); }
