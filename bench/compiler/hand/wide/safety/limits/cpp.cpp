#include <iostream>
#include <string>
int main(int argc, char **argv) {
  long n = std::stol(argv[1]);
  volatile long i = 0;
  while (n == 0) i = i + 1;
  std::cout << n + 1 << "\n";
}
