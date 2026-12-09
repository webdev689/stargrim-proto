---
type: rule
---
# Small Files

A source file holds at most 600 lines; a test file at most 800. A file that needs more is two modules. Code that
wires modules together (a host) wires; it does not implement.

**Why.** DFO Online's files grew until they had to be split by force.

**Checked by.** The size check ([[Checks]]).
