---
type: procedure
---
# Making a Change

1. **Branch** from an up-to-date `main` ([[Branches and Merging]]).
2. **Make one change**, small enough to merge within days ([[Short Branches, Green Main]]). A file it grows that
   sits within about 20 lines of its cap ([[Small Files]]: 600 lines, 800 for a test file) is split first, in its own
   commit.
3. **Test the behaviour** you added or changed ([[Testing]]).
4. **Update the note** of every system whose behaviour changed, or write one ([[Writing Notes]]).
5. **Run `cargo xtask repo` and the tests of what changed** until they pass, after the last edit (`npm ci` once
   first): `cargo test -p` and `cargo clippy -q -p <crate> --all-targets -- -D warnings` on each crate changed. Never
   the whole `cargo xtask check`: CI runs it on the pull request, and that is what says a change is done.
6. **Open a pull request.** Its description says what changed, why, and how it was tested. History goes here, not in
   the code or the bible. A change a player would notice carries `## Patch notes: <title>`, a list in STE
   ([[Patch Notes]]). When the branch takes on more asks, rewrite the title and description against
   `git diff origin/main...HEAD`: every test, file and number they name exists on the head.
7. **Ask the owner**, then merge with a merge commit once CI is green on the branch's latest commit, and delete the
   branch ([[Branches and Merging]]). Every merge into `main` and every deploy waits for the owner's yes, every time. A
   merge publishes the test links ([[The Test Links Are Served From GitHub Pages]]), so its yes covers that.

## Done means

- `cargo xtask check` passes in CI on the branch's head.
- Every behaviour change has a test and an up-to-date note.
- Nothing in the change invents game design: design comes from the owner ([[Stargrim]]).
