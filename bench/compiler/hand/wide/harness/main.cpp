// main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
#include "prog.cpp"
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <string_view>
#include <unordered_map>
#include <vector>

static const char *cur;
static FILE *out;
static std::string text() { const char *s = cur; while (*cur != '\n') cur++; return std::string(s, cur++); }
static long num() { return std::atol(text().c_str()); }
static auto list(auto read) { std::vector<decltype(read())> v; long n = num(); v.reserve(n); while (n--) v.push_back(read()); return v; }
static auto map(auto read) { std::unordered_map<std::string, decltype(read())> m; for (long n = num(); n--;) { auto k = text(); m.emplace(std::move(k), read()); } return m; }
static auto opt(auto read) { return num() ? std::optional(read()) : std::nullopt; }
static void put(long n) { std::fprintf(out, "%ld\n", n); }
static void put(std::string_view s) { std::fwrite(s.data(), 1, s.size(), out); std::fputc('\n', out); }
/*GLUE*/

int main(int argc, char **argv) {
  std::string whole;
  FILE *f = std::fopen(argv[1], "rb");
  char buffer[4096];
  for (size_t n; (n = std::fread(buffer, 1, sizeof buffer, f));) whole.append(buffer, n);
  std::fclose(f);
  long reps = std::atol(argv[2]), warm = std::atol(argv[3]), ns = 0;
  out = std::fopen("rows.txt", "wb");
  cur = whole.data();
  auto xs = list(read_in);
  put(long(xs.size()));
  for (auto &x : xs) write_out(solve(x));
  std::fclose(out);
  for (long k = 0; k < reps + warm; k++) {
    cur = whole.data();
    auto xs = list(read_in);
    auto t = std::chrono::steady_clock::now();
    for (auto &x : xs) { auto o = solve(x); __asm__ volatile("" : : "r"(&o) : "memory"); }
    if (k >= warm) ns += (std::chrono::steady_clock::now() - t).count();
  }
  out = std::fopen("ns.txt", "wb");
  put(ns);
  std::fclose(out);
}
