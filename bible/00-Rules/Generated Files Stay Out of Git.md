---
type: rule
---
# Generated Files Stay Out of Git

Anything a tool makes (forge renders, bakes, web builds) is generated from sources in the repository and stored
outside git. The web build is built by CI and published to GitHub Pages
([[The Test Links Are Served From GitHub Pages]]). Git holds the sources and the tools, never their output. No file
in git is over 1 MB, except in folders kept as their authors ship them.

**Why.** DFO Online kept its forge renders in git, on branches of their own, and its deploy needed size guards.

**Checked by.** The assets check ([[Checks]]).
