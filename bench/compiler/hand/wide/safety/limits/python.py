import sys

n, i = int(sys.argv[1]), 0
while n == 0:
    i = (i + 1) % 1000
print(n + 1)
