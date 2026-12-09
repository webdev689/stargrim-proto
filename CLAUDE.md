# CLAUDE.md

Stargrim, the owner's own game, built from No Shores. The client is strict TypeScript drawing with WebGPU only; the
server and the game's rules are Rust, with the server the sole authority. Everything else is in the Obsidian vault
`bible/`: start at `bible/Home.md`, and `bible/Hand-off.md` says where the work stands.

## Musts

- **The owner sets the vision.** Never invent game design. Record a decision only once the owner makes it, in the
  owner's words (`bible/04-Procedures/Recording a Decision.md`). When a choice is the owner's, ask.
  A question names only what the player sees or does, one effect a question, no code names or multipliers; for a new
  effect the owner names, first ask what it should look like, or which game's version they picture (a word for
  something the game has means that thing). Before asking, look for the answer in the owner's own words: their scope
  words ("for now", "only") settle scope, and an ask with one case today is built for the cases to come.
- **More organisation, less bloat.** Whatever comes from No Shores comes over better organised and smaller
  (`bible/04-Procedures/Taking From No Shores.md`).
- **Done means `cargo xtask check` passes in CI on the pull request's head.** Before a push, run `cargo xtask repo`
  and the tests of what changed (after `npm ci` once). CI runs the whole check, and a merge waits for it to be green.
- **Ask before merging or deploying.** A pull request for each change; merge into `main`, deploy or release only
  after the owner says yes, every time. A merge publishes the test links to GitHub Pages, so its yes covers that.
- **Follow the rules** in `bible/00-Rules/Rules.md`. A new rule or check needs the owner's agreement.
- **Verify before claiming.** Before saying something is not in the source, check the file it would be in; until
  then call the claim "unchecked". Say "tested offline" or "tested live"; never call something fixed without the
  check that shows it. A run that is not of the head names the commit it covered; `cargo xtask check` prints it last.
  A cause, and every fact a question or a status claim puts to the owner, is first reproduced (a failing test, a
  scratch run) or traced through the code that delivers it, and checked against standing rules; else it is called
  unchecked. Report an edit only once its result is back.

## Every session

1. Read `bible/Hand-off.md`. Before resuming work from it or starting a new change, list the account's running
   sessions; if one names the same branch, plan or work, stop and ask.
2. At the end, rewrite `bible/Hand-off.md`. Each open pull request is one line under "Open pull requests" (its number
   and title), appended to that list; its detail stays in the pull request.

## Commands

- `cargo xtask check`: the check CI runs. `cargo xtask repo`: only the repo checks.

## Taking from No Shores and pull requests

- Take a piece of No Shores when a test link needs it; record it in `bible/06-Port/From No Shores.md`.
- A pull request says what changed, why, and how it was tested. History goes there, never in the code or the bible.
