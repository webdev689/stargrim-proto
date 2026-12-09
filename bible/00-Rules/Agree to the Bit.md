---
type: rule
---
# Agree to the Bit

The game's rules give the same result, to the bit, wherever they run. They are written once, in Rust, and the same
code runs on the server and in the browser: the server runs it as the authority, and a page that plays alone or
predicts runs it compiled to WebAssembly ([[The Test Links Play Alone First, the Shared World After]]). The TypeScript
client never decides an outcome. Inside the rules, maths goes through operations IEEE-754 rounds exactly (+ - * / and
square root) or through a pure-Rust maths library compiled into them, never through the platform's `sin`, `exp` or
`powf`. No clocks, no unseeded randomness and no iteration over unordered maps in a result.

**Why.** A shared world's server checks what clients do, and every machine must see the same outcome. DFO Online made
browsers agree by hand; No Shores, and Stargrim after it, hold it by construction: one copy of the rules, compiled for
each target.

**Checked by.** The lints step ([[Checks]]), for the platform's maths and clocks (`clippy.toml`); review, for
randomness and unordered maps. Agreement tests come with the first rules crate ([[Testing]]).
