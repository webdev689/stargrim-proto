---
type: reference
---
# Testing

Tests say what the code does ([[Tests Check Behaviour]]). They run in `cargo xtask check`, which CI runs on every pull
request's head; before a push, what [[Making a Change]] (step 5) names runs.

## Where tests live

- **Rust unit tests** sit with the code: a `mod tests` at the foot of the file, or a sibling `<name>_tests.rs`
  included with `#[path]` when the cases are long.
- **Integration tests** for a crate's public behaviour go in its `tests/` folder.
- **TypeScript tests**, with the client, sit beside the code as `<name>.test.ts` and use Node's own runner.
- **Agreement tests**, with the first rules crate, run the same inputs natively and as WebAssembly and compare the
  bits ([[Agree to the Bit]]).
