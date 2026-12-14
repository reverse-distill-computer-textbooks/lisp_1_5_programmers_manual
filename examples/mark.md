# Marking, cycles, and roots

A cell stays live if it is reachable from a root through zero or more references. A tracing collector follows references from roots; an unreachable cycle can be reclaimed because no traversal from a root enters it. The lab models a three-cell heap, two reference slots per cell, and one sentinel for an empty slot. It returns a liveness mask, not an allocator or a reproduction of the IBM implementation.

[Python](mark.py) · [Rust](mark.rs)

```sh
python3 examples/mark.py
rustc --edition=2021 examples/mark.rs -o /tmp/mark
/tmp/mark
rustc --edition=2021 --test examples/mark.rs -o /tmp/mark-test
/tmp/mark-test
```

```text
heap/root fixtures: 32768
kept=011; swept=100
```

The mark routine visits each discovered cell once. An independent transitive-closure oracle checks all 4,096 two-slot heap configurations and all eight root masks. In the demo, cells 0 and 1 form a rooted cycle; cell 2 points to itself but has no root or incoming reference from a live cell. The live-mask complement is what a sweep could reclaim in the model. Real collectors also have to find all roots, account for concurrent mutations if any, and preserve allocator metadata.
