---
type: reference
code:
  - package.json
  - rust-toolchain.toml
  - Cargo.toml
  - clippy.toml
  - rustfmt.toml
  - .prettierrc.json
---
# Toolchain

## Rust (the rules, the server, the tooling)

- **Rust 1.97.0**, pinned in `rust-toolchain.toml` with `rustfmt`, `clippy` and the `wasm32-unknown-unknown` target,
  which the rules need to run in the browser ([[Agree to the Bit]]).
- **Edition 2024**, one workspace. Every crate takes the workspace's lints. Unsafe code is denied. Clippy warnings are
  errors, and `clippy.toml` refuses the platform's own trigonometry and clocks everywhere.
- **Build profiles**: debug builds optimise dependencies fully and our own crates lightly, so they run at a usable
  speed and still rebuild quickly, and keep line tables only, so a backtrace still names its files and lines.

## TypeScript (the client)

- **Node 22.18 or later** and npm. For now npm holds Prettier alone, which formats everything outside the folders
  `.prettierignore` names. TypeScript, Vite, ESLint and the client's tests come with the client, as No Shores holds
  them: TypeScript strict with only erasable syntax, Node's own test runner, ESLint with spelled-out names.
- **Prettier**, 120 columns, No Shores' settings.

## The page (the client)

WebGPU only, as No Shores: no WebGL anywhere ([[Stargrim Is TypeScript and Rust, and Light on the CPU]]).
