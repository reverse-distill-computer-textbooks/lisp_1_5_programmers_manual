# Appendix A. A map of the system primitives

Treat this appendix as a historical API reference rather than a modern language standard. It catalogs the routines and constants available to the August 1962 system. Look up argument conventions and return values as well as names: two functions that look alike may differ in when their arguments are evaluated or whether they destructively change an object.

| Need | Follow these entries |
| --- | --- |
| Select or build structure | `car`, `cdr`, `cons`, composed selectors |
| Compare symbols or structures | `eq`, `equal`, `atom`, `null` |
| Transform and search lists | `maplist`, `member`, `append`, `reverse` |
| Evaluate or control evaluation | `eval`, `apply`, `evalquote`, `quote`, `cond`, `function` |
| Change a binding or property | `set`, `setq`, `cset`, `get`, `deflist`, `remprop` |
| Compute with numbers | `plus`, `times`, `difference`, `quotient`, numerical predicates |
| Diagnose or operate the running image | `trace`, `count`, `errorset`, `compile`, `lap` |

**Why and when.** Start with the catalog when porting an example: seeing `FSUBR` should immediately make you check raw operands, seeing `APVAL` makes you check symbol value storage, and a pseudo-function may matter for what it changes rather than what it returns. Availability is a property of this system image, not Common Lisp.

**Worked example.** Compare `(QUOTE (CAR X))` to applying `CAR` to a list supplied as a value. The first receives an unevaluated tree and returns it intact. The second selects from an already-formed pair. Replacing `QUOTE` with an ordinary eager wrapper would evaluate `(CAR X)` first, changing both errors and results.

**Q: Is `MAPLIST` a mapping over individual elements?** Its callback receives successive suffixes. Use the CAR of the suffix if the operation only needs the head.
