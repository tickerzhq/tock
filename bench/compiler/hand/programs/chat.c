#include <stdlib.h>
#include <string.h>

typedef struct { long at; const char *who, *text; } Message;
typedef struct { long n; Message *items; } In;
typedef struct { const char *who; long first, last; char *text; size_t size; char *reply; } Block;
typedef struct { long n; Block *items; } Out;

Out solve(const In *x) {
  Out blocks = {0, malloc(x->n * sizeof(Block))};
  for (long k = 0; k < x->n; k++) {
    const Message *m = &x->items[k];
    const char *text = m->text;
    char *reply = NULL;
    if (text[0] == '@') {
      const char *space = strchr(text, ' ');
      if (space && space - text > 1) {
        reply = strndup(text + 1, space - text - 1);
        text = space + 1;
      }
    }
    size_t size = strlen(text);
    Block *last = blocks.n > 0 ? &blocks.items[blocks.n - 1] : NULL;
    if (!reply && last && strcmp(last->who, m->who) == 0 && m->at - last->last <= 5) {
      last->last = m->at;
      last->text = realloc(last->text, last->size + 3 + size + 1);
      memcpy(last->text + last->size, " / ", 3);
      memcpy(last->text + last->size + 3, text, size + 1);
      last->size += 3 + size;
    } else {
      char *copy = malloc(size + 1);
      memcpy(copy, text, size + 1);
      blocks.items[blocks.n++] = (Block){m->who, m->at, m->at, copy, size, reply};
    }
  }
  return blocks;
}

void release(Out *o) {
  for (long i = 0; i < o->n; i++) {
    free(o->items[i].text);
    free(o->items[i].reply);
  }
  free(o->items);
}
