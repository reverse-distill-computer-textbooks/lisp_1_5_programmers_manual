# Appendix C. LAP and symbolic IBM instructions

LAP is the historical two-pass assembler. Assembly statements are Lisp objects in list form; the object code they describe is stored in machine words. First determine layout and record labels, then resolve fields and write the words. An origin may be numeric, a defined symbol, or `NIL` for the next available binary-program address. Location `*` allows expressions referring to the assembly position. Address operands may require resolving quoted S-expressions, literals or the machinery that implements special variables.

**Why and when.** The Lisp-shaped input makes it straightforward for the compiler to generate assembler without printing and retokenizing text. It also lets a programmer see exactly when a symbolic reference turns into a machine address. Use modern assembler intuition for labels and relocation but not modern instruction widths, register conventions or object formats.

**Worked example.** Suppose a synthetic three-word assembly begins at octal 200, an initial instruction names `DONE`, another instruction follows, and `DONE` labels the third word. Pass one assigns `DONE=202₈`; pass two fills the first instruction's target field with that address. It does not change the instruction's other fields. At a new origin of octal 220 the same symbolic target becomes octal 222.

**Q: Why does a quoted Lisp object referenced by assembled code need special care?** Its address is embedded in code; the runtime must keep the object reachable so that address stays valid.

**Q: Why two passes?** A reference may precede the declaration that reveals its location.
