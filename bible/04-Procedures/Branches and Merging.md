---
type: procedure
---
# Branches and Merging

- **`main` always passes**, and branches stay short ([[Short Branches, Green Main]]). Nothing merges red.
- **One branch, one change.** Name it for the change (`combat/recoil`, `vault/port-notes`). A Claude session works on
  the branch its session names.
- **Merge `main` into the branch** to catch up. Never rewrite a branch once pushed: its pull request and other
  sessions read it.
- **Merge in one step, trailers included:** `git merge --no-ff -m "<message>" -m "<trailers>" <branch>`, each `-m` a
  paragraph, the trailers one to a line. Never amend after a merge: one that fast-forwarded made no commit, so the
  amend rewrites the branch's own last commit.
- **Resolve a conflict hunk by hunk.** `git checkout --ours`/`--theirs <file>` takes the whole file, dropping the other
  side's clean edits elsewhere in it; take one side's conflicting hunks with `git merge-file -p --ours <ours> <base>
  <theirs>`, then check the other side's edits are still there with `git diff`.
- **Check a merge before making it.** `git merge-tree --write-tree --name-only HEAD origin/main` prints a tree even
  for a conflicted merge: read its exit status (1 for a conflict). To test what CI tests, the branch merged with
  `main`, `git merge --no-commit --no-ff origin/main`, test, then `git merge --abort`.
- **Merge a pull request with a merge commit**, on the owner's yes ([[Making a Change]], step 7), so `main` reads as
  one merge per change, and delete the branch.
- **Bring it up to date first.** Just before the merge, merge `main` into the pull request's branch, and merge once
  CI is green on that head with `main` unmoved. If `main` moved meanwhile, catch up again.
