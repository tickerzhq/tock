// spawn <times> <command...>: runs the command that many times, one after another, and prints its wall time in nanoseconds and the memory it had, in KB.
// Each run is made twice: once left alone, for the time, and once stopped by the system as it is about to end, for the memory.
// The memory is the larger of two numbers of the system: the most it ever had, which Linux counts roughly, a few hundred KB off for a small program,
// and what it has at its end, counted page by page. What `wait4` says is not used: it has a floor, the memory of the process that started the program.
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ptrace.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static long line(int pid, const char *file, const char *name) {
  char path[64], text[4096];
  snprintf(path, sizeof path, "/proc/%d/%s", pid, file);
  int f = open(path, O_RDONLY);
  long n = f < 0 ? -1 : read(f, text, sizeof text - 1);
  if (f >= 0) close(f);
  if (n < 0) return -1;
  text[n] = 0;
  char *at = strstr(text, name);
  return at ? atol(at + strlen(name)) : -1;
}

static long memory(char **command) {
  int status, kb = -1, pid = fork();
  if (pid == 0) {
    ptrace(PTRACE_TRACEME, 0, 0, 0);
    execvp(*command, command);
    _exit(127);
  }
  waitpid(pid, &status, 0); // the new program is there and has not begun
  ptrace(PTRACE_SETOPTIONS, pid, 0, PTRACE_O_TRACEEXIT | PTRACE_O_TRACEEXEC | PTRACE_O_EXITKILL);
  for (int pass = 0;;) {
    ptrace(PTRACE_CONT, pid, 0, pass);
    if (waitpid(pid, &status, 0) < 0 || !WIFSTOPPED(status)) return status ? -1 : kb;
    pass = 0;
    if (status >> 8 == (SIGTRAP | PTRACE_EVENT_EXIT << 8)) {
      long most = line(pid, "status", "VmHWM:"), last = line(pid, "smaps_rollup", "\nRss:");
      if (most < 0 || last < 0) return -1;
      kb = most > last ? most : last;
    } else if (status >> 16 == 0) pass = WSTOPSIG(status); // a signal of its own, which Java for one uses. What is left is a program that becomes another one, as Elixir's does.
  }
}

int main(int argc, char **argv) {
  for (int i = atoi(argv[1]); i > 0; i--) {
    struct timespec a, b;
    int status;
    clock_gettime(CLOCK_MONOTONIC, &a);
    pid_t pid = vfork();
    if (pid == 0) {
      execvp(argv[2], argv + 2);
      _exit(127);
    }
    waitpid(pid, &status, 0);
    clock_gettime(CLOCK_MONOTONIC, &b);
    long kb = memory(argv + 2);
    if (status != 0 || kb < 0) return 1;
    printf("%ld %ld\n", (b.tv_sec - a.tv_sec) * 1000000000L + b.tv_nsec - a.tv_nsec, kb);
  }
}
