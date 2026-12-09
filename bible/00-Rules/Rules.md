---
type: index
---
# Rules

Thirteen rules, No Shores' own, carried over whole ([[Everything Follows, the Toolkit, the Bible and No Bloat]]). Each
is in force everywhere from the first commit: no baselines, no ratchets, no list of exceptions waiting to shrink. Most
are checked by `cargo xtask check` ([[Checks]]); the rest are held in review. They come from what DFO Online taught No
Shores, written up in No Shores' bible (`bible/00-Rules/Lessons from DFO.md` in `webdev689/no-shores-source`). A new
rule needs the owner's agreement.

| Rule | In short | Checked by |
|---|---|---|
| [[Own Work]] | Everything in the repo is made by us or by our tools | assets check, review |
| [[Agree to the Bit]] | The game's rules are written once, in Rust, and run the same on the server and in the browser | lints, review |
| [[Small Files]] | A source file holds 600 lines at most, a test file 800 | size check |
| [[Names Say What They Are]] | Names are spelled out | clippy |
| [[Comments Say Why]] | Eight lines at most, and no history | comments check |
| [[Notes Say How It Works Now]] | Each system has a note, updated in the same change | vault and note history checks, review |
| [[Tests Check Behaviour]] | Tests pin what the code does, never where its lines sit | review |
| [[Short Branches, Green Main]] | Small changes, merged within days; main always passes | CI, review |
| [[Generated Files Stay Out of Git]] | Renders, bakes and builds live outside git | assets check |
| [[Versions Are Not Counters]] | Migrations by timestamp, protocol versions by hash | review |
| [[Plain Text]] | Text is easily explained, never AI text, never bloat | plain text check, review |
| [[Dialogue]] | Short lines, short scenes, no em dashes, every line heard, never as if AI wrote it | review |
| [[Patch Notes]] | Written in ASD-STE100 Simplified Technical English | review |

Where a rule is held in review alone, its check comes over from No Shores with the first code it reads: ESLint with
the client, the dialogue check with the first line spoken, the versions check with the first migration, the
patch-notes check with the first change a player sees ([[Taking From No Shores]]).
