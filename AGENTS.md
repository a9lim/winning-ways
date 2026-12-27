# AGENTS.md — Winning Ways

Winning Ways is a Balatro mod on Steamodded. Card values are Conway's numbers and games. The engine, values, value-drawn
card fronts, Moves, ω eating, the jokers, the Blinds and the decks are built. `DESIGN.md` is the source of truth for the rules: its
**Decided** sections are agreed, and its **Candidates** wait on a9. Git history records what changed.

## Stance

- **The maths is exact.** Every value a card holds is a real surreal number or short game, and every rule is a
  theorem or definition from the literature. Where a mechanic is Balatro-layer rather than maths (ω's bonus chips),
  `DESIGN.md` says so. A game is approximated by its mean or its stops only where a rule calls for it.
- **ogdoad is the oracle, not a dependency.** The `ogdoad` crate (`~/Work/ogdoad`) generates fixtures and checks
  claims. ogdoad is AGPL, so none of its code ships in this MIT mod; the runtime is pure Lua.
- **Facts are checked before they're written down.** Each goes into `DESIGN.md` § 10 with how it was checked, or
  is marked standard, so a reader can tell a verified claim from a recalled one.
- **Sources are credited in the README.** UnStable's ranks inspired this mod, and its code is never copied.

## Map

| path | role |
| --- | --- |
| `main.lua` | entry point; the `WinningWays` global; loads the engine as `WinningWays.engine` |
| `src/engine/num.lua` | numbers a·ω² + k·ω + x: order, arithmetic, sign expansions, simplest numbers, notation |
| `src/engine/game.lua` | short games over those numbers: canonical form, order, sums, stops, thermographs, heat, cool |
| `src/engine/nim.lua` | nim arithmetic on the ranks 0–15 (F₁₆) |
| `src/engine/play.lua` | how a hand of values scores, and the ranks a value plays as |
| `src/engine/hands.lua` | which rank each card plays as: the candidate assignments for a hand |
| `src/fronts.lua` | what a value looks like (`F.spec`) and that look composed as a 71×95 grid (`F.compose`); pure Lua, like the engine |
| `src/ranks.lua` | the born ranks 0, 1 and the Cavalier (C, between J and Q), and ω, past the Ace |
| `src/cards.lua` | values on cards (rank + modifier), hand reading (evaluate, get_id, get_X_same), chips |
| `src/faces.lua` | puts composed fronts on cards (one canvas per look, in place of the front sprite), and the tooltip |
| `src/omega.lua` | the played row adding up: who eats and merges with whom, growth, destruction, always-scores |
| `src/moves.lua` | the Move consumables, the Omega Spectral and the Game Packs; each effect is `WW.MOVES[key].apply` |
| `src/jokers.lua` | the jokers; their rules are plain functions (`WW.bouton`, `WW.mex_of`, `WW.missing_pairs`, `WW.extra_ranks`) |
| `src/blinds.lua` | the Boss Blinds: The Heap and The Misère |
| `src/decks.lua` | the Field Deck and the Ordinal Deck |
| `src/shop.lua` | where the run meets the mod: modifiers on cards vanilla deals, the two vouchers, the Game Tag |
| `src/font.lua` | attaches Fable's symbol font (ω ½ ↑ …) as a fallback to Balatro's pixel font |
| `src/lab.lua` | the modifier sample the tests use, and the Laboratory Deck (only with `WINNINGWAYS_LAB=1`) |
| `localization/en-us.lua` | all text, in vanilla's voice (see Text) |
| `art/` | Fable's sheet programs on `art/pixel.py`; `art/build.py` rebuilds `assets/`; `art/NOTES.md` has provenance |
| `assets/parts.lua` | built by `art/parts.py`: the index alphabet, pips, layouts and inks that `src/fronts.lua` composes from |
| `tools/fixtures/` | a small Rust program that regenerates `tests/fixtures/ogdoad.lua` from ogdoad |
| `tests/` | unit tests on LuaJIT (`known_test.lua`, `ogdoad_test.lua`, `hands_test.lua`, `fronts_test.lua`); `ingame.lua` |
| `DESIGN.md` | the rules; § 11 is the engine |

Engine modules (`src/engine/`) are pure Lua with no game state; `src/cards.lua` is where they meet the game.
Inside it, `Gm` is the engine's game module, named so because `G` is Balatro's global and a local `G` would shadow it.
Each one takes the shared engine table as its chunk argument
(`loadfile(path)(E)` in tests, `SMODS.load_file(path)(E)` in the game), and they load in the order num, game, nim,
play, hands. Values print and parse in one ASCII notation (`3`, `-7/2`, `w/2-1`, `w^2+w`, `{9|5}`), which doubles as the
save format.

## Verify

- `scripts/test` runs the unit tests on LuaJIT. It uses `luajit` from PATH, or borrows an unfused copy of the LÖVE
  runtime from the local Balatro install. Nothing gets installed on the Mac, which is deliberately Homebrew-free.
- `tests/main.lua` lists the suites; each suite file returns a function that takes `test(name, body)`.
- `scripts/runtest` plays a real run on the Field Deck through the game's own code: it picks the Small Blind, plays
  scripted hands, uses a Move, tries each joker and The Heap, merges ωs and lifts one to ω², redeems the vouchers
  and opens the Game Tag's pack, and checks every score to the chip. `G.F_NO_SAVING` is set, and the script also backs up and
  restores the save files. It is the only test of the scoring path as the game runs it, so run it after any change
  to scoring, eating or the Moves. If the game crashes, close it (`pkill -f Balatro.app/Contents/MacOS`) before the
  next run.
- `scripts/sheet <png> [lc|hc]` draws a sheet of composed fronts without the game, on a mock body (courts and Aces
  show only what we add). It's the quick look after a change to `src/fronts.lua` or `art/parts.py`.
- `WINNINGWAYS_SHOWCASE=<png> balala` lays out the born ranks and every kind of value-drawn front beside vanilla
  cards, screenshots them and quits; add `WINNINGWAYS_SHOWCASE_PALETTE=lc|hc` to force the palette (the settings are
  put back). `WINNINGWAYS_SHOWCASE_SET=moves` (with the vouchers) or `=jokers` shows those instead, and `=omega` shows
  ω cards, ω² cards and wilds on every enhancement and edition. It's the check for an art or drawing change. `=tooltips` hovers each card in turn and
  saves one shot per tooltip as `<png>-<key>.png`, the check for a text change.
- `WINNINGWAYS_RUNTEST_SHOT=<prefix> scripts/runtest` also saves two screenshots of the run (The Heap's chip, the
  Field Deck's back, the jokers in their slots) as `<prefix>-1.png` and `<prefix>-2.png`.
- An engine change has to keep the ogdoad fixtures passing. They're regenerated with
  `cargo run --release --manifest-path tools/fixtures/Cargo.toml` (seconds, deterministic) only when the generator
  itself changes, since fixtures regenerated to match the engine would check nothing.
- `scripts/selftest` boots the game with `tests/ingame.lua`, checks at the main menu that the engine loaded and
  works on the game's own LuaJIT, and quits. It needs Steam running (`open -g -a Steam`) and the mod in `Mods/`.
  Grow it as content arrives, following Quintessence's self-test (`~/Work/quintessence/tests/ingame.lua`).

## Text

Tooltips read like vanilla's, which is the model for every line (the game's own `localization/en-us.lua`, inside
`Balatro.love`):

- Short lines, about 22 characters, two to four of them; no full stops. Numbers and key words go in
  `{C:attention}`, Mult in `{C:mult}`, `{X:mult,C:white}`, Chips in `{C:chips}`.
- Vanilla's phrasings where one fits: "Played cards give … when scored", "This Joker gains …", "(Currently …)",
  "Start run with …", "Select … cards, convert the left card …", "(Drag to rearrange)", "(ex: … -> …)", and a
  `{s:0.8}` line for an aside. Moves take the Tarots' verbs (Fuses, Converts, Creates), and Omega the Spectrals' (Add).
- `{C:ww_move}` names a Move, as `{C:tarot}` names a Tarot.
- A term of art gets its own info box (`ww_hot`, `ww_mex`, `ww_nim_sum`, `ww_omega`, `ww_ace_cycle`) through
  `info_queue`, the way a Tarot shows the enhancement it gives, so the card's own text can stay short.
- The self-test renders every tooltip and fails on an unfilled `#1#` or a missing key.

## Dev setup

`~/Library/Application Support/Balatro/Mods/WinningWays` is a symlink to this repo; balala leaves symlinked checkouts
alone. `balala` launches the game, and `balala logs -f` follows its log.

## Release

Bump `version` in `WinningWays.json`, add a `CHANGELOG.md` entry, run the tests, then tag `vX.Y.Z` and publish a
GitHub release (`a9lim/winning-ways`). CI runs the unit tests on every push.

## Art

Fable (run as a subagent with `model: fable`) draws the art as code, derived from or traced from Balatro's own
sprites so it reads as vanilla. That's the same approach as Quintessence (`~/Work/quintessence/art/NOTES.md`).
- `art/vanilla.py` reads the game's textures from the installed `Balatro.love`. Nothing from the archive is stored as
  source, but built PNGs can contain LocalThunk's pixels, and `assets/NOTICE.md` lists which.
- UnStable (MIT) is a second reference; its sheets go in `art/ref/`, which is gitignored.
- 1x is the master and 2x its exact nearest-neighbour double.
- The high-contrast deck comes from vanilla's `8BitDeck_opt2`, not from re-inking the normal one.
- **Quintessence** (a9's suit mod, `~/Work/quintessence`) adds a Wild suit. The rank fronts' fifth row is our born
  ranks in that suit, built by `art/quint.py` from Quintessence's own sheets, which it reads at build time from
  `../quintessence/assets/1x` (override with `QUINTESSENCE_ASSETS`). `src/ranks.lua` maps `quint_Wild` to that row,
  and the self-test's Quintessence checks run whenever it's installed.
- The Lua side depends on the sheet sizes and cell orders listed in `art/NOTES.md`, and on `assets/parts.lua`,
  which `art/parts.py` builds. That table holds LocalThunk's pip and glyph shapes as data, so it lives in `assets/`
  and `assets/NOTICE.md` lists it; nothing in `art/` holds a vanilla pixel.
- **Fronts are composed, not drawn per value.** `src/fronts.lua` must keep reproducing vanilla's own 2 to 10 from
  the parts (the self-test checks every pixel), so a change to a layout or a pip is a change to `art/parts.py`.
