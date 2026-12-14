# Appendix B. Walking the actual evaluator

The specification follows the control transfer among `evalquote`, `eval`, `apply` and helpers for evaluating lists and conditionals. The key case distinction is **an expression to interpret** versus **an argument value already supplied to a function**. An association list plays the role of a stack of temporary bindings, with the nearest matching entry selected. Numbers are self-evaluating; atomic expressions can use an APVAL or a binding; `QUOTE` returns untouched data.

**Why and when.** Use this dispatch model to predict the behavior of programs crossing interpreted and compiled boundaries. Representation tags on symbols distinguish ordinary and special entries: a source `EXPR` and machine `SUBR` process values, whereas `FEXPR` and `FSUBR` receive unevaluated operands and context. This internal evaluator describes a specific runtime and is not a spec for every later Lisp.

**Worked example.** Let the a-list hold `(X . B)`. Evaluating `(CONS X (QUOTE NIL))` obtains the values `B` and `NIL`, then constructs `(B)`. Evaluating `(QUOTE (CONS X NIL))` returns the literal three-element form without ever looking up `X`. Passing a function with its saved a-list under the `FUNARG` representation gives the interpreter an environment to use when that function is applied.

**Q: Why not evaluate every list operand before dispatching?** That would make an error in an unselected `COND` branch observable and would defeat `QUOTE`.

**Q: Is an a-list equivalent to a single mutable global variable table?** No. Shadowing works because multiple bindings can coexist and the lookup order matters.
