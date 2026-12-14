# Appendix D. Compiling Lisp in Lisp

The compiler was initially a Lisp program run by the interpreter; next it compiled itself. The compiled output could then be saved as assembly and used to build future images without repeating that slow bootstrap. Compiling a named routine finds its `EXPR` or `FEXPR`, generates LAP, assembles, and on success removes the source definition from its property list. Normally compiled and interpreted callees can interoperate, but the compiler needs to know special forms used by the routine at compile time.

**Binding classes.** Ordinary compiled locals are fast frame/register entities and are not a generic mechanism for cross-function free references. `SPECIAL` gives generated code a named location whose prior contents are saved and restored as appropriate for dynamic bindings. `COMMON` supports sharing bindings with interpreted code through the a-list. These are historical roles, not synonyms for declarations in current Lisps. A nested function used with `FUNCTION` needs special scrutiny when referencing variables bound outside it; test compiled behavior rather than assuming modern lexical closure semantics.

**Why and when.** Interpret first to debug each function, compile stable hot paths, then rerun the same fixtures over all caller/callee combinations that rely on shared bindings. `excise` removes the compiler (and can reclaim related machinery) when the image no longer needs on-board compilation.

**Worked example.** Suppose a caller binds `LIMIT` and a separately defined helper calculates `(LESSP N LIMIT)`. Declare the cross-boundary binding with the runtime convention that both sides can see, or better, pass `LIMIT` explicitly. Compile only the caller and rerun the test with two different limits; repeating after compiling only the helper catches asymmetries that an all-interpreted run misses.

**Q: Does a compiled function require every ordinary callee to be compiled first?** No. The ordinary callee can be resolved at run time, but special forms are a documented compile-time exception.
