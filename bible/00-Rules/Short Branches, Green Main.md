---
type: rule
---
# Short Branches, Green Main

`main` always passes `cargo xtask check`. Work happens on short branches, each a small change merged within a few
days: a branch that cannot merge in days is too big, so split it, or merge the finished part switched off, never
parked on a branch. No integration branches: two changes that depend on each other go in order, the first merged
before the second. No branches that hold generated output ([[Generated Files Stay Out of Git]]).

**Why.** DFO Online's branches lived long, and a branch that lives long spends its time catching up.

**Checked by.** CI's check on every pull request ([[Checks]]), and review. The procedure: [[Branches and Merging]].
