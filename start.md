# Start here

LISP 1.5 makes the difference between code and data depend on how an expression is used, not on how it looks. Under quotation, a pair is data. In an evaluation context, a form may name an operation. Beneath the language, memory cells and machine words impose their own constraints.

![Expression versus evaluation](images/evaluation.svg)

## Evaluator lab

Use constructed expressions to see how quotation and lazy branching avoid evaluating part of a form. The [evaluator lab](examples/evaluator.md) models a narrow family of expressions rather than re-creating the 1962 machine.

[Python evaluator](examples/evaluator.py) · [Rust evaluator](examples/evaluator.rs)

## Heap marking lab

Reachability from roots determines which cells a tracing collector must retain. The [marking lab](examples/mark.md) shows why a rooted cycle survives but an isolated cycle need not.

[Python marking](examples/mark.py) · [Rust marking](examples/mark.rs)

## Study route

- Start with [the representation and evaluation rules](chapters/01.md).
- Compare [interpretation and the programming system](chapters/02.md) with [the storage model](chapters/07.md).
- Then read the [program example](chapters/08.md) to see how the pieces were used on a symbolic task.
