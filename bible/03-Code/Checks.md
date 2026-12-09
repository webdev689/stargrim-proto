---
type: reference
code:
  - crates/xtask/src/main.rs
  - crates/xtask/src/checks/mod.rs#run_all
  - crates/xtask/src/toolchain.rs#STEPS
  - .github/workflows/ci.yml
---
# Checks

`cargo xtask check` is the one check every change passes, and what CI runs on every pull request and on `main`
(`ci.yml`). Its last line is the verdict and the commit it covered. `cargo xtask repo` runs only the repo checks, in
about a second; `cargo xtask decisions` lists the owner's decisions over the files a branch changed, through each
note's `code:`.

## The repo checks

Each is a pure function over the repository's files, tested on made-up input beside it.

| Check | What it holds | Rule |
|---|---|---|
| layout | Only the listed top-level entries (`TOP_LEVEL`); every folder under `crates/` is a crate named after it | [[Code Map]] |
| size | A source file holds 600 lines at most, a test file 800 | [[Small Files]] |
| comments | A Rust comment holds 8 lines at most and no history (dates, pull request numbers, who asked) | [[Comments Say Why]] |
| assets | No file over 1 MB, no built file, and pictures, sounds and models only in `bible/Attachments/` | [[Own Work]], [[Generated Files Stay Out of Git]] |
| crates | Each crate uses only the crates and outside crates its row in `CRATES` allows, and no crate holds unsafe code | [[Code Map]], [[Agree to the Bit]] |
| vault | Every wiki link and every `code:` path resolves, and no note's line runs past 120 characters | [[Notes Say How It Works Now]] |
| note history | No note holds history: an old value, an earlier plan, or "previously" | [[Notes Say How It Works Now]] |
| plain text | A content file's strings are short, with no padding words and no em dash | [[Plain Text]] |

The co-dev's toolkit, kept as its author ships it, is outside the size, comments and assets checks.

## The toolchain's steps

After the repo checks, in the order a failure is cheapest to read: Rust's format (`cargo fmt`), Prettier's format,
Rust's lints (Clippy, warnings as errors) and Rust's tests. Each new kind of code adds its steps with its first file:
the client brings ESLint, the type check, its tests and its build ([[Taking From No Shores]]).
