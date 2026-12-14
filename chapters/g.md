# Appendix G. Memory regions and collector mechanics

The implementation manages separate regions for compiled binary instructions, the push-down mechanism, full-word objects and ordinary list cells. Pointers have meaning partly because their address class tells the collector which representation applies. The collector follows references from roots including the object list, the active portion of the push-down list, and other designated runtime references. Free-storage cells are marked via their sign; full-word marks have a separate bit table. Unmarked storage is chained into allocation lists and transient marks are cleared.

**Why and when.** Tracing reachability rather than counting owners handles dead cycles and places no reference-count bookkeeping on each pointer assignment. A collector safe point must expose every live pointer, even a temporary value held while computing a second argument. Merely saving a few globals would lose such values.

**Worked example.** Let a root point to pair A with references to B and C; C refers back to A. Pairs D and E refer to each other but nowhere from A, B, C or any other root. Mark A, B and C, with the second visit to A stopped by the mark. Reclaim D and E. If an active stack word pointed to D, mark both D and E too.

**Q: Why scan only the active part of the push-down space?** Old stack contents no longer represent live activations; treating them as roots would retain otherwise dead objects.

**Q: Does this collector move the marked objects?** The described reclaim procedure rebuilds available-word lists from unmarked words and leaves marked objects in place.


Try the independent [heap marking lab](../start.md#heap-marking-lab) to compare rooted and unrooted cycles.
