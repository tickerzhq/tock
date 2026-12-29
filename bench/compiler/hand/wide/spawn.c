// spawn <times> <command...>: runs the command that many times, one after another, and prints its wall time in nanoseconds and its peak resident memory in KB.
// It is small and static, because Linux counts the memory a process had before it became the command.
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

int main(int argc, char **argv) {
  for (int i = atoi(argv[1]); i > 0; i--) {
    struct timespec a, b;
    struct rusage use;
    int status;
    clock_gettime(CLOCK_MONOTONIC, &a);
    pid_t pid = vfork();
    if (pid == 0) {
      execvp(argv[2], argv + 2);
      _exit(127);
    }
    wait4(pid, &status, 0, &use);
    clock_gettime(CLOCK_MONOTONIC, &b);
    if (status != 0) return 1;
    printf("%ld %ld\n", (b.tv_sec - a.tv_sec) * 1000000000L + b.tv_nsec - a.tv_nsec, use.ru_maxrss);
  }
}
