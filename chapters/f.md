# Appendix F. Reading, printing, and operating on characters

The reader converts external text into objects, and the printer converts objects back into an external representation. Both sit above a machine-level character stream; a capital character might serve as a character object, appear inside a packed print name, or be part of a record being transferred. These representations are not interchangeable.

- **Representation and classification.** The historical character coding uses BCD-oriented full words, with up to six characters packed into a word. Functions such as `liter`, `digit`, `opchar` and `dash` test character objects; the last covers both historical minus punches.
- **Building names.** A working token buffer called BOFFO supports constructing print-name or numeric representations. `mknam` builds a name structure and clears the buffer; `numob` builds a numeric object. `intern` resolves an explicit print name through the object list, reusing an existing symbol when present. `unpack` exposes the character objects in a packed word up to the filler.
- **Input and output operations.** Character operations let custom readers inspect the input without imposing Lisp's entire grammar. Expression input and output sit at a higher level. Card/tape input, printer page controls and use of scratch tapes are machine- and job-specific; separate these from the meaning of an expression.

**Why and when.** Use the expression reader for ordinary data and a character reader when you must attach new syntax or parse a separate format. Separate tokenization, numeric conversion and name interning when porting a reader; otherwise a typo in the symbol table can masquerade as a parsing failure.

**Worked example.** Read `(NODE NODE)`. Physical occurrences of the text are distinct, but both are interning requests for the same symbol, and the resulting CAR positions can hold the same symbolic reference. The list cells that hold those references are still separate. A dotted pair such as `(NODE . END)` illustrates why reading a pair is not simply splitting a line on blanks.

**Q: Does interning change a variable binding?** No. It resolves a name to a symbolic object; binding lookup is a subsequent evaluation operation.
