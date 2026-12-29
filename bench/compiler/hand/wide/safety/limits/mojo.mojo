from std.sys import argv


def main() raises:
    var n = Int(argv()[1])
    var i = 0
    while n == 0:
        i = (i + 1) % 1000
    print(n + 1 + i)
