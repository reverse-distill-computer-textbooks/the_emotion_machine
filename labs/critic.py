"""Toy method switch, not a cognitive or clinical model."""
import sys


def solve(stalls, limit, cost):
    spent = 0
    for bad in stalls:
        spent += 1
        if not bad:
            return "direct", spent
        if spent == limit:
            return "alternate", spent + cost
    return "alternate", spent + cost


def test():
    count = 0
    for n in range(9):
        for mask in range(1 << n):
            trace = [(mask >> i) & 1 for i in range(n)]
            for limit in range(1, 7):
                visible = trace[:limit]
                expected = (
                    ("direct", visible.index(0) + 1)
                    if 0 in visible else ("alternate", len(visible) + 3)
                )
                assert solve(trace, limit, 3) == expected
                count += 1
    print(f"{count} switch comparisons passed")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        for limit in (2, 4):
            method, ticks = solve([1, 1, 1, 0], limit, 3)
            print(f"limit={limit} method={method} ticks={ticks}")
