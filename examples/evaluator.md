# Evaluating a small S-expression subset

Programs here are already-built syntax trees. QUOTE returns data unchanged; CONS joins two values; CAR and CDR project its first part and tail; ATOM checks whether a value is a symbol. Our two-branch COND evaluates its test first and evaluates only the selected branch. NIL is false, including when quoted. CAR or CDR of an atom raises an error by design.

[Python](evaluator.py) · [Rust](evaluator.rs)

```sh
python3 examples/evaluator.py
rustc --edition=2021 examples/evaluator.rs -o /tmp/lisp15-eval
/tmp/lisp15-eval
rustc --edition=2021 --test examples/evaluator.rs -o /tmp/lisp15-eval-test
/tmp/lisp15-eval-test
```

```text
constructed pair fixtures: 1444; guarded branch fixtures: 38
quoted pair cdr: GREEN
lazy branch: OK
```

The checks construct 38 finite values of depth at most two and test every ordered pair. The original supplied values are the oracle for projection, with an additional test for the unselected branch containing an invalid expression. This miniature has neither a reader nor function definitions, an environment, numeric tower, historical memory layout, or full clause-list COND. It is not a LISP 1.5 emulator. In particular, do not infer modern Common Lisp’s behavior for CAR of NIL from this lab.

**Try it:** Replace the guard with a false atom. In this model only NIL is false; an unfamiliar symbol in quoted data still counts as true.
