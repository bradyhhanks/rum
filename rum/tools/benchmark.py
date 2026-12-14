# Creates a UM program that executes exactly 50 million instructions.
import struct
import sys


def op(code, a, b, c):
    return (code << 28) | (a << 6) | (b << 3) | c


def value(a, n):
    return (13 << 28) | (a << 25) | n


program = [
    value(0, 1),
    value(1, 12499998),
    value(2, 0),
    op(6, 3, 2, 2),  # r3 = -1 (unsigned)
    value(4, 11),     # halt address
    value(5, 7),      # loop address
    value(6, 0),
    op(0, 6, 4, 0),  # default to halt
    op(3, 1, 1, 3),  # decrement counter
    op(0, 6, 5, 1),  # jump back if counter is not zero
    op(12, 0, 2, 6),
    op(7, 0, 0, 0),
]

filename = sys.argv[1] if len(sys.argv) > 1 else "benchmark.um"
with open(filename, "wb") as f:
    for word in program:
        f.write(struct.pack(">I", word))
