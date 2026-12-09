---
type: reference
code:
  - crates/xtask/src/checks/layout.rs#TOP_LEVEL
  - crates/xtask/src/checks/crates.rs#CRATES
---
# Code Map

Where things live, and the note to read next. The layout check holds the top level to a fixed list (`TOP_LEVEL`); a
new top-level folder is a decision, made in the same change as its entry here. A folder arrives with its first file.

## The top level

| Path | What it holds |
|---|---|
| `crates/` | Every Rust crate, one folder each, named after its crate (below) |
| `bible/` | This vault |
| `.github/workflows/` | CI (`ci.yml`): `cargo xtask check` on every pull request and on `main` ([[Checks]]) |
| `.cargo/config.toml` | Cargo's alias `xtask`, so `cargo xtask <command>` runs the repository's checks |
| The root's files | The workspace's and the tools' settings (Cargo, npm, Prettier, Clippy, rustfmt, the Rust toolchain, git and the editor; [[Toolchain]]), and `CLAUDE.md`, `README.md` and `LICENSE` |

## The Rust crates

Each crate is declared in the crates check's table, which says which other crates and outside crates it may use
(`CRATES`, [[Checks]]). The game's rules will be crates with no graphics, network, files or clock, so the server and
the browser compute the same bits ([[Agree to the Bit]]).

| Crate | What it is | May use |
|---|---|---|
| `xtask` | A tool: the repository's own checks, `cargo xtask check` ([[Checks]]) | anything |
