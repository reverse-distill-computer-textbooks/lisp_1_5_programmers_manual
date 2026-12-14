"""Reachability in a three-cell teaching heap, not a runtime GC."""
from itertools import product


def mark(heap, roots):
    seen=0
    pending=[i for i in range(3) if roots>>i&1]
    while pending:
        i=pending.pop()
        if seen>>i&1:
            continue
        seen |= 1<<i
        pending.extend(j for j in heap[i] if j!=3)
    return seen


def check():
    for slots in product(range(4), repeat=6):
        h=[slots[i:i+2] for i in (0,2,4)]
        reach=[[(i==j or j in h[i]) for j in range(3)] for i in range(3)]
        for k in range(3):
            for i in range(3):
                for j in range(3):
                    reach[i][j] |= reach[i][k] and reach[k][j]
        for roots in range(8):
            wanted=sum(1<<j for j in range(3) if any(roots>>i&1 and reach[i][j] for i in range(3)))
            assert mark(h,roots)==wanted
    return 4096*8


if __name__=="__main__":
    print(f"heap/root fixtures: {check()}")
    h=[(1,3),(0,3),(2,3)]
    print(f"kept={mark(h,1):03b}; swept={7^mark(h,1):03b}")
