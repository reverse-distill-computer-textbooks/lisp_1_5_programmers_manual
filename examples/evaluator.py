"""Tiny S-expression evaluator. Inputs are constructed AST nodes, not text."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Pair:
    car: object
    cdr: object


NIL = "NIL"
T = "T"


def ev(expr):
    op, *args = expr
    if op == "QUOTE":
        return args[0]
    if op == "COND":
        test, yes, no = args
        return ev(no if ev(test) == NIL else yes)
    a = ev(args[0])
    if op == "CONS":
        return Pair(a, ev(args[1]))
    if op == "ATOM":
        return NIL if isinstance(a, Pair) else T
    if op in ("CAR", "CDR"):
        if not isinstance(a, Pair):
            raise ValueError(f"{op} needs a pair")
        return a.car if op == "CAR" else a.cdr
    raise ValueError("unknown form")


def q(data):
    return ("QUOTE", data)


def check():
    atoms = [NIL, "BLUE"]
    level1 = atoms + [Pair(a, b) for a in atoms for b in atoms]
    data = atoms + [Pair(a, b) for a in level1 for b in level1]
    count = 0
    for a in data:
        for b in data:
            node = ("CONS", q(a), q(b))
            assert ev(("CAR", node)) == a
            assert ev(("CDR", node)) == b
            assert ev(("ATOM", node)) == NIL
            count += 1
    dead = ("CAR", q("BLUE"))
    for a in data:
        truth = a != NIL
        expr = ("COND", q(a), q("OK") if truth else dead, dead if truth else q("OK"))
        assert ev(expr) == "OK"
        assert ev(("ATOM", q(a))) == (T if isinstance(a, str) else NIL)
    try:
        ev(dead)
    except ValueError:
        pass
    else:
        raise AssertionError("CAR of an atom must fail in this subset")
    return count,len(data)


if __name__ == "__main__":
    pairs, tests = check()
    print(f"constructed pair fixtures: {pairs}; guarded branch fixtures: {tests}")
    print("quoted pair cdr:", ev(("CDR", q(Pair("BLUE", "GREEN")))))
    print("lazy branch:", ev(("COND", q(NIL), ("CAR", q(NIL)), q("OK"))))
