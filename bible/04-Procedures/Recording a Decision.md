---
type: procedure
---
# Recording a Decision

When the owner decides something, it gets a note in `05-Decisions`, made from the Decision template:

- **Title**: the decision, as a short statement.
- **Properties**: `type: decision`, the `date`, and `status` (in force, or replaced by another decision).
- **The owner's words**, quoted exactly as written. An answer to a question quotes the question as it was put, then
  the answer.
- **What it settles**: the plain consequences, and nothing the owner did not say.
- **Links** to the rules and notes it affects, and a link to it from them.

Once a decision is recorded, list each code path it governs, and change each with a test, or list it in the
[[Hand-off]] as not yet built.

A decision that changes is not edited away: mark it replaced, link its successor, and record the new one. Only the
owner makes decisions; Claude records them and never writes one the owner did not make. Where the owner hands a
system over ("take some autonomy"), Claude's choices in building it go in one note named for it, typed `claude-calls`,
linking the owner's decision it builds on. Each choice is the owner's to change.
