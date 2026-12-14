# Appendix E. Overlord and the batch image

Overlord is the job monitor, not the Lisp evaluator. It loads a saved machine image, processes control cards and hands evaluation packets to the language system. The tape names `SYSTAP`, `SYSTMP`, `SYSPIT`, `SYSPOT`, and `SYSPPT` indicate system image, temporary image, input, output, and punch streams respectively. Physical drive assignments can be configured.

It accepts octal corrections to absolute machine words and control cards including `TAPE`, `SIZE`, `DUMP`, `TEST` (also `TST`), `SET`, `SETSET`, `DEBUG` and `FIN`. `SIZE` belongs to initial system construction, with distinct allocations for binary code, push-down, full words and free storage. `DEBUG` is **not** simply “turn on tracing”: it drops the object list after reading the packet, to recover storage. Ordinary symbol reading afterward is not supported in that mode. Console switches can affect whether the job reads or prints online, writes output records and returns control to the monitor.

**Why and when.** A frozen image amortizes system initialization and keeps reusable machine and Lisp definitions together. Keep experimental runs in `TEST` and only save an image after checking it. A human-readable source deck still matters because an image hides its provenance.

**Worked example.** Let S0 be the startup state. A successful `SET` loads library L and creates S1 on SYSTMP. A `TEST` starts at S1, defines experimental F and prints its value, then restores S1. A future run launched from that temporary image sees L but not F; the previous run's output tape can still contain F's printout.

**Q: Does restoring SYSTMP necessarily restore output files too?** No. It restores core memory, not already emitted records.
