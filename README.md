# Stargrim

A space action RPG in a shared world, built from No Shores. Private and proprietary. The client is TypeScript drawing
with WebGPU; the server and the game's rules are Rust.

## Start

```sh
npm ci              # once: the TypeScript tools
cargo xtask check   # everything CI runs
cargo xtask repo    # only the repo checks, in about a second
```

Rust 1.97.0 is pinned in `rust-toolchain.toml`; `rustup` installs it on first use. Node 22.18 or later.

## The bible

`bible/` is an Obsidian vault: open the folder as a vault. Start at `bible/Home.md`. It holds how things work now,
the rules every change follows, the procedures, and the owner's decisions.
