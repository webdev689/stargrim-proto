---
type: rule
---
# Versions Are Not Counters

A database migration is named by its UTC timestamp, so two branches never claim the same number. A protocol or data
version is computed from what it describes (a hash of the schema), never bumped by hand.

**Why.** DFO Online's version counters collided across parallel branches, and renumbering them took commits of their
own.

**Checked by.** Review, until the first migration brings the versions check over from No Shores.
