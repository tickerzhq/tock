#pragma once
#include <stdlib.h>
#include <string.h>

typedef struct { const char *key; long value; } Entry;
typedef struct { Entry *slots; size_t size, used; } Table;

static Entry *slot(const Table *t, const char *key) {
  size_t h = 14695981039346656037u;
  for (const char *s = key; *s; s++) h = (h ^ (unsigned char)*s) * 1099511628211u;
  for (size_t i = h & (t->size - 1);; i = (i + 1) & (t->size - 1))
    if (!t->slots[i].key || strcmp(t->slots[i].key, key) == 0) return &t->slots[i];
}

static Table table_new(void) { return (Table){calloc(8, sizeof(Entry)), 8, 0}; }

static long *table_get(const Table *t, const char *key) {
  Entry *e = slot(t, key);
  return e->key ? &e->value : NULL;
}

static void table_set(Table *t, const char *key, long value) {
  Entry *e = slot(t, key);
  if (!e->key) {
    if (4 * (t->used + 1) > 3 * t->size) {
      Table big = {calloc(2 * t->size, sizeof(Entry)), 2 * t->size, t->used};
      for (size_t i = 0; i < t->size; i++)
        if (t->slots[i].key) *slot(&big, t->slots[i].key) = t->slots[i];
      free(t->slots);
      *t = big;
      e = slot(t, key);
    }
    t->used++;
  }
  *e = (Entry){key, value};
}
