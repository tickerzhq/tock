# brand

tock's mark is a disk cut once into two pieces that fit: a T and its socket. [`mark.tock`](mark.tock) is a program in
tock's own language, and it is the logo: the site's build runs it and draws the header, the icons and the
share cards from its answer, and so do the pictures here. Nothing is drawn by hand, and every color is a design token.

| File | Size | For |
|---|---|---|
| `social-preview.png` | 1280×640, under 1 MB | GitHub's social preview (Settings → Social preview), and any link card. The site's home share card, at GitHub's size |
| `mark-live-dark.svg`, `mark-live-light.svg` | 664×300 | The README header, on GitHub's dark and light pages: the logo while someone edits its program. `site/scripts/icons.mjs` draws it |
| `x-header.png` | 1500×500 | The header of an X profile: what the home page's two small programs are given and answer, one disk a value. [`tablet.tock`](tablet.tock) lays it out |
| `readme-dark.png`, `readme-light.png` | 1660×760, shown at 830 | The compiler refusing a program, as a still. The README showed it before the logo took its place |
| `preview.txt` | | The exact compiler output in that still |
| `playground-dark.png`, `playground-light.png` | 2560×1406, shown at 830 | The README's demo: the real playground compiling the starter program, retaken by `site/scripts/readme-shot.mjs` |

`mark.svg` and `brand.tokens.json` here are the brand kit's sources, and
[`site/scripts/icons.mjs`](../site/scripts/icons.mjs) writes both from what `mark.tock` answers and the tokens. From `site/`,
`npm run icons` draws those, the tab's `icon.svg` and the VS Code icon, then runs
[`site/scripts/brand-kit.mjs`](../site/scripts/brand-kit.mjs), which makes `favicon.ico` (16, 32, 48), a 180 px
`apple-icon.png`, the manifest's 192, 512 and maskable 512, and the whole kit in
[`site/public/brand/kit`](../site/public/brand/kit): profile pictures, Icon Composer layers, and the bare mark in
color, black and white (its README says which file goes where). It runs before every build of the site.
Every page's share card is drawn at build by `site/src/lib/card.tsx`. Both are in [`site/DESIGN.md`](../site/DESIGN.md).

## The mark

- Two colors: the T in bone (`mark-piece`) and the socket in clay (`mark-socket`); ink and deep clay on a pale ground.
- One color, black or white, only where print or a platform allows no more.
- Beside it, the name: `tock` in Marcellus. Nothing else: no tagline in the lockup, no gradient, no tile unless a
  platform needs one.
- Leave at least the width of the T's stem free on every side.
- Don't redraw it. Change `mark.tock` or the tokens and run `npm run icons` in `site/`; `npm test` fails until you do.

`mark.tock` also draws the cut of each kind of value in the language (null, bool, number, text, list, map).
[`site/DESIGN.md`](../site/DESIGN.md) says what they mean and how the mark was chosen.

## The pattern

[`tablet.tock`](tablet.tock) takes any value and writes it in the cuts, one disk for each value in reading order. Use real
values, never disks picked for their looks. Keep the gap between two disks; a pattern may run off the edge, a mark may not.
On the home page every answer of the runner is written this way under its JSON.

## Colors

The README header sits on GitHub's own page color, so it reads as part of the page. Everything on it, and on
the social preview, is a token from `site/tokens/`:

| | dark | light |
|---|---|---|
| page | `#0d1117` (GitHub), `#060e0f` on the social preview (`surface-page`) | `#ffffff` (GitHub) |
| text (`text-primary`) | `#eaf2f1` | `#07191d` |
| quiet: `$`, rustc's gutter (`text-tertiary`) | `#839797` | `#596a6b` |
| error and ngmi (`state-error`) | `#fd736d` | `#be3313` |

## Keeping it true

```sh
cargo build --release
node brand/make.mjs
```

`make.mjs` runs the compiler on `tests/fixtures/rug.shi` and redraws the pictures: the README header from what it says, the social preview from the home page, in
Marcellus and Geist Mono from `site/src/fonts`, with the mark from `site/scripts/icons.mjs` and the colors from
`site/scripts/tokens.mjs`.
`tests/brand.rs` compares today's output with `preview.txt`, so when a message changes, `cargo test` fails
until the pictures are redrawn. On a new machine: `cd brand && npm install && npx playwright install chromium`.

## Voice

The compiler is the voice: lowercase, deadpan, short, trench slang that is always precise about what went
wrong. A joke that hides the error is a bad joke. Every message still says the file, the line and the reason.

- Do: `error: not on our watch, anon` then the exact line and `` `rug!` is a banned move``.
- Don't: a joke with no location, or a location with no joke.
- Do: name the real Rust it becomes (`declare_id!`, `Result<()>`). Don't: hide the generated code.
