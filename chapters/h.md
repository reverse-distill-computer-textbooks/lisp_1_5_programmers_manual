# Appendix H. Recursion and the push-down store

A recursive call suspends its caller while retaining sufficient information for the continuation: returned control goes to the right point, and saved arguments and intermediate values remain available. The push-down list provides last-in-first-out storage for outstanding calls. In machine code the appendices distinguish the act of passing arguments to a callee from saving values needed after a call; reconstruct the lifetime of each register rather than assuming that registers are naturally private to recursive invocations.

**Why and when.** Recursion is a natural formulation for expressions that nest indefinitely or for operations that reduce an input before combining the subresults. Separate the abstract algorithm from a finite machine's maximum push-down depth. For a linear traversal, use iterative accumulation or verify a tail-call implementation before assuming it runs in constant space.

**Worked example.** For `SUM(xs) = CAR(xs) + SUM(CDR(xs))` with empty sum 0, input `(4 7 2)` first pushes contexts that still need +4, +7 and +2. The base returns 0. Pop the contexts in reverse order: 2, then 9, then 13. At the deepest point all three continuations are outstanding, although the same procedure text represents all three calls.

**Q: Could a single global temporary hold the pending addend?** Not across nested calls: the inner call overwrites it before the suspended caller uses it.

**Q: Does a base case alone prove termination?** No. The recursive path must make progress toward it, and the data domain must honor the assumption (e.g., a finite proper list with no cycle).
