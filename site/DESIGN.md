# tock.tickerz.com: design

The source of truth for how the site looks and why. Change it in the same pull request as the look.
For the brand (the mark, the compiler's own output, the voice) see [`brand/README.md`](../brand/README.md).

## The idea

A clock makes one sound and people hear tick, tock: the meaning is in the listener. tock is a language that doesn't say
anything, so the site shows objects before it says anything about them.

**One carved object per page.** Each is a thing whose shape is the page's point, cut with the language's own marks
(`src/lib/marks.ts`), and rendered with Blender from code (`brand/objects`). Nothing is a stock picture and no mark is
decoration: the programs on the ball are the twelve in `bench/wordless`.

| page | object | why |
|---|---|---|
| home | a sealed ball covered in marks | writing began as [clay balls with the count sealed inside](https://sites.utexas.edu/dsb/tokens/the-evolution-of-writing/) |
| /origin | tablets, pressed as you type | the page is the experiment |
| /genesis | a cylinder rolling out clay | the pattern is Wolfram's rule 30: a small rule, a large world |
| /world | dark and pale stones meeting | two populations |
| /live | one bone split in two | a tally stick: only the right halves agree |
| /lab | four pointed tools | what presses a mark |
| /docs | a clay tablet drilled with rows of holes | everything written down, in order |
| /benchmarks | four pillars | heights beside heights |
| /research | five marked stones in a line | one question after another |
| /proofs | a row of stone weights | anyone can weigh it again |
| /use | one marked stone in a plain black wall | tock set into something somebody else built |
| /roadmap | standing stones going into the dark | five, ten, twenty, forty years |
| /play/lean | two pieces cut to fit | a proof holds by its shape |
| /built | an arch | it stands on its own middle stone |
| /history | an old coin | it started with money |
| /tour | a tablet a lesson | |
| /exploits | a tablet broken in two | |
| /opinions | a heavy stamp | the compiler says no |
| /keywords | a tray of small tablets | |

## The site map

tock.tickerz.com is the language and what Tickerz Labs found out with it: one site (Dec 29 2026). The bar has five places, each a
word that says what is behind it:

| place | what is there |
|---|---|
| Docs | `/docs`: start, learn, look up, understand. Every file in `docs/`, the skill, the changelog, the playground and the tour |
| Playground | `/play` |
| Benchmarks | `/benchmarks`: tock beside other languages, wins and losses, and how each run was made |
| Research | `/research`: every study in `bench/` and every Labs result: a question, an answer, a day, its data |
| Use it | `/use`: the package, the MCP server, HTTP and the GitHub Action, with one request to send |
| Proofs | `/proofs`: what Lean checks, what other people's kernels accept, an answer with its proof |

**Whose it is.** The bar opens with Tickerz's mark (to tickerz.com), a slash and the product's own name, as Vercel's does on nextjs.org and
ai-sdk.dev: `tock` with its mark, or `Labs` on `/research` and everything under it, which is where labs.tickerz.com forwards. The caret beside
the name lists the five parts of Tickerz with the current one marked, and the footer's last group lists the same five. They are written once, in
`web/navigation.tock`. The list is the browser's own popover, not Base UI, so it opens before any script has loaded. The bar is 64px high.
`tests/parts.spec.ts` holds this from 320 to 1920.

Search opens on every page (the button, `/`, Command K or Control K) and finds pages, studies, lessons, words and headings. Below 64rem the five places
move into the menu. The footer holds every page in groups. A page is never more than two steps from the bar.

**It publishes itself.** `scripts/library.mjs` finds every write-up in the repository and makes its page, its share card, its Markdown twin,
its place in the search, the site map, `llms.txt`, `machines.txt` and `library.json`. Nobody keeps a list. A study needs three things or the
build stops: a question as its title, its answer in bold, and the day it ran. `scripts/library.test.mjs` fails when a folder of results has no page.
Numbers and the words about them ("level with", "ahead of") are made from the result files (`bench/compiler/hand/wide/standing.mjs`).

**The game.** `/exploits#spot` asks a reader for the line that lost the money, one hack at a time, shortest program first, and then
times the compiler on the same program in the same browser. Each line is a button, the arrow keys walk them, and on a phone the
answer stays at the bottom of the screen. There is no time limit: the clock only counts.

**Old addresses work.** `/scoreboard` is `/benchmarks`, and an old `/#place` goes to where the place is now (`Moved.tsx`).

## How a page is laid out

Built for a phone first. `src/app/system.css` and `src/components/site` are the system; `Plate.tsx` and `objects.css` draw the objects.

1. **Opening.** On a page to watch (home, the experiments), a `Plate`: the object fills the window, one line, one sentence, one button. On a page to
   read or search, a `Head`: the line and what is here on the left, the object on the right, and the content starts in the first window.
2. **Sections.** One ruled sheet. Each section has a number and a label in mono, a heading, one sentence, and its content open under it. The rhythm is
   64px and 96px from 900px. Nothing a reader came for is behind a closed row; a drawer is only for a long table under the thing it details.
   The home page stays under 9.5 windows on a desktop and 13 on a phone; `tests/site.spec.ts` holds it. What does not fit gets a page.
3. **Lists are tables.** `Studies` sets a day or a code, the question and the answer on the same three columns everywhere.
4. **Reading pages** (`Reader`): the section's pages on the left, the text at 65 characters, "On this page" on the right, then the source, the data
   and the next page. Below 1100px the text alone, with both lists in one menu above it.
5. **The end.** A footer in groups, then one row: the name, the version, the theme.

The menu is the collection itself. The home's ball turns when dragged: sixty photographs a degree and a half apart, fetched
after the page has settled, skipped with data saver, still with reduced motion.

**The mark talks.** Its two pieces part, light comes out, and it knocks, one knock for each sign: high for a sign that stands, low for
one turned over. On the home page the pictures and the knocks are made in the reader's browser by a tock program,
[`run/voice.tock`](run/voice.tock), with the launch film's own kit ([`film/launch/kit.tock`](../film/launch/kit.tock)) in front of it.
`npm run voice` compiles it. The first speaker is bone and clay, a stranger is dark stone. Sound plays only when someone presses for
it, and the mouths stay shut with reduced motion. `Evolution` shows how the language came to be: each step is the thing itself, from the
kept runs, never a drawing of it.

**Sealed bids are the home page's ball.** `Sealed` on /proofs shows sealed balls, from five of the photographs the home page turns, under
one light. The answer appears only after the reader's own device has checked its proof, and is read out of the proof.

Signals in the demos are `Tablet`s: the eight lights a network sees are eight pits, what it sends is one mark. Bone is the
first of two peoples and what works; clay is the second and what is sent; black stone is a stranger or a failure. Red is still an error and a loss.

The ground, the text tones, bone and clay are tock's own, from the carved objects. The type scale, weights, spacing, radii, control
heights and motion are tickerz.com's, so the two sites are one family with two palettes. Both themes work: the objects
have no background of their own, except the horizon, which is always night.

## Structure

The site follows Tickerz's layout at 390 and 1440. Both projects use Next.js 16, React 19,
Tailwind 4, Base UI, self-hosted Geist and Phosphor icons. The [web programs](web) define
the page compositions, navigation and sitemap. The React components in each `Screen.tsx`
provide rendering and interaction. The source view on `/built` reads its own program.

- **Tailwind on the tokens** (`src/app/tw.css`): the theme is cleared and refilled with names for tock's tokens
  (`bg-raised`, `text-ink-2`, `text-section`, `rounded-card`), so a class can only reach a token. Breakpoints are the
  grid's only: `sm` 600, `md` 900, `lg` 1100. No preflight: pages still on CSS modules keep their element styles, and
  `globals.css` sits in the base layer so a utility on an element wins over it, as tickerz.com sets it.
- **Spacing is Tailwind's 4px step, with tickerz.com's numbers** (`tk-home.css`): a section is 80px, a hairline, 32px,
  the heading (48 and 24 on a phone), its content 40px under (28); the homepage uses the tighter spacing below. Cards are
  16px apart (12 on a phone) with 16px inside; a row is 20px above and below; actions are 8px apart.
- **Controls on Base UI**: the phone menu is a Dialog (`src/components/ui/Sheet.tsx`, tickerz.com's), the Tickerz panel uses
  Tabs with an indicator that slides 300ms on ease out expo (tickerz.com's reveal; no bounce, none for reduced motion).
- **Checked** by `tests/grid.spec.ts` at 390, 768, 1024 and 1440: every section starts on the gutter, the editor and recount on
  column 5 at tablet width and column 7 on desktop, sections are spaced alike in 4px steps, cards in a row are one size, rows are 44px or more.
  A separate check measures navigation, control wrapping and translation at 13 widths from 320 to 1920.

- **Frame and grid.** A 1440px frame, 16px outer margins on phones, 32px from 600 and 48px from 1100, 4 columns on a phone, 8 from 600px,
  12 from 1100px, 16px apart. Layout changes only at 600, 900 and 1100 (`globals.css`).
- **Icons** use Phosphor through the shared Glyph component, with the same glyph as tickerz.com and Labs for every name
  the sites share (a caret for back and next, an arrow up and right for a link out, an arrow only where one value becomes
  another). The brand mark and the four
  language diagrams are original artwork. Status icons always accompany readable text.

## Proof routes

The local CSV picker extracts one calendar date per row on the device. It can generate a display-only rule for up to 512 dated rows. The receipt hashes the normalized date column.

Lean replay exports a proof of the tally over supplied daily dates and an unsigned JSON receipt. The receipt records the date window, readings, hashes and proof. The browser only exports the proof. Lean runs separately. The sample is checked by the Lean kernel in CI.
`/benchmarks` displays dated measurements from `bench/` and labels comparisons that have yet to run.

## The mark

A disk, cut once into two pieces that fit: a T, and the socket it came out of. `brand/mark.tock` is the logo. It is a
program in the language of `bench/`, it runs on every build, and what it answers (`src/generated/mark.json`) is what the
header, every icon, every share card and the pictures in `brand/` draw. `npm test` runs it twice, on the interpreter and
compiled to a native program where rustc is installed, and fails if the two answers differ.

- **Whole numbers.** The language has no decimals, so every length in the mark is a Fibonacci number: disk 89, socket 55, peg 34,
  cut 21, the peg's center 13 below the middle. 55 - 34 is the cut, and so is the floor under the socket, 89 - 55 - 13.
  Neighbors in that series are close to the golden ratio apart. Only the points where the cut meets the rim are rounded.
- **One cut.** It is 21 wide along its whole length, which is why the pieces fit. A test measures it.
- **Two colors.** The T is bone and the socket is clay (`mark-piece`, `mark-socket`); on a pale page, ink and deep clay.
  In one color the space between them reads as a U first, so use two wherever two are possible.
- **No tile**, except where a platform needs one: then the site's own page color.
- **Motion.** The T lifts out of its socket and drops back in. Nothing else moves.

The language has six kinds of value, and each has its own cut of the same disk: `null`, `bool`, `number`, `text`, `list`
and `map`. A piece fits only its own socket. `/built` shows them, and `<Sign cut="list" />` draws one. Use a cut only for
the kind of value it stands for.

Any value can be written in those cuts, one disk for each value inside it, in reading order: a list or a map first, then what
it holds. `brand/tablet.tock` does it and is the pattern (`brand/x-header.png`). The runner writes each answer that way under its
JSON (`src/lib/tablet.ts`), and a test holds the two together. A disk says the kind of a value, never which one.

Where it comes from: before writing, people in Mesopotamia kept accounts with small clay tokens, each shape standing for
one kind of thing, and later sealed them in a clay ball with their shapes pressed on the outside, so anyone could check
the inside without breaking it (Denise Schmandt-Besserat, sites.utexas.edu/dsb; how far each shape can be read is
still argued over). The ball on the home page is one of those.

How it was chosen, Dec 28 2026: it came out of five rounds of
drawings made by programs, compared with 3,480 real marks (simple-icons), then shown unnamed among known ones to AI
judges, who are not people. In black, the last judge gave it 27 of 40: above Umbraco (25), Zig (23) and Railway (20),
below Supabase (32), Deno (31), Linear (30) and Svelte (29), and called it well made but close to a transit sign. The nearest real mark is Umbraco's, a U inside a disk. None of this is a trademark search.

## Icons

Nothing is copied by hand. `npm run icons` draws all of them from the program and the tokens, and it runs before every
`npm run dev` and `npm run build`. `npm test` fails when a committed file is not what it draws.

| file | size | why |
|---|---|---|
| `src/app/icon.svg` | any | the tab: the bare disk, in the colors of the reader's light or dark tab bar |
| `src/app/favicon.ico` | 16, 32, 48 | for crawlers, feed readers and anything that asks for `/favicon.ico` without reading the page |
| `src/app/apple-icon.png` | 180 | iOS reads neither SVG nor the manifest. Full bleed: iOS rounds the corners and paints transparent ones black |
| `public/icons/icon-192.png`, `icon-512.png` | 192, 512 | the manifest (`src/app/manifest.ts`) |
| `public/icons/icon-maskable-512.png` | 512 | full bleed, the mark inside the middle 80% that Android's circles and squircles keep |

On a tile the mark spans 72% of it, and 88% below 64 px so it reads at 16.

## The signal

`#teach` is the first thing under the hero: a language with no words in it. A visitor sets eight lights. One small network
turns them into a signal, eight marks each up or down, its partner reads it back, and a stranger gets it wrong until it is
shown four examples. It runs in the browser (`src/lib/teach.ts`, about 10 ms a round) on the code the loop at
labs.tickerz.com runs, and opens on the round the film shows. `scripts/teach.test.mjs` pins that round: 0, 0, 0, 6 and then
64 of 64. A wrong light is red and is also counted in words. A light that is on takes the mark's own color, so it reads in
both themes. The 64 marks are eight wide on a desktop and sixteen on a phone, where the buttons sit above them.

The older scene, four signals that mean different things to two groups, opens inside "Can they learn to understand?".
Its shared links (`#contact`) open that row.

## The race

`#race` on the home page draws `bench/compiler/hand/wide/wide.json`: 23 languages on the same 14 programs, best first, with
one menu for the eight measures and for the speed on any one program. The first six show, and tock with its place when it
is not among them. A button shows the rest. tock's bar is clay and every other bar is one gray, so color only says which
one is ours. The sentence under it comes from the numbers and says who is first when it is not tock. The headline is
typed, and `scripts/icons.test.mjs` fails when a new timing makes it untrue. No measure and no program is left out. Each
language is one line, on a phone too, so the home page stays within its height limit (`tests/site.spec.ts`).

## The loop

`#loop` on the home page is the experiment at labs.tickerz.com, live: the biggest saving so far as two programs, then its last
32 rounds, newest first. A round that found a shorter program is the mark. One that did not is a disk nobody has cut. The
server reads the feed at most every two minutes (`src/lib/loop.ts`). When the feed does not answer, the page shows
`src/data/loop.json` with that copy's own date (`npm run loop` renews it). Rows are 8, 16 or 32 disks wide, so the last
one is never short.

The programs in the loop and the studies under it change by themselves, and so does the height of the page. The home shows
three studies, and two on a phone, to stay within its height limit whatever they are.

## Share cards

A card is the page seen from far away: its carved object, its own headline and the mark. Nothing else. A feed shows a
card about 350 px wide, so anything smaller than the headline is not read there.

- Every page has its own 1200 x 630 card, drawn at build by `src/lib/card.tsx`. Each route has an
  `opengraph-image.tsx` with two facts: the page, which picks the object (`src/lib/objects.ts`), and the line, which is
  the page's own h1. The lessons share one route (`tour/[slug]/card`) and each
  shows a tablet.
- The line is as large as the ground beside the stone allows. The template draws it, reads the pixels, and steps down
  until no letter comes within 20 px of the stone. A line that fits at no size fails the build, so a card can't ship
  with its words on the object. Objects with no edge (the stones, the tray, the horizon) cover the card and fade under
  the words, as they do on the page.
- `/p/<code>`, a shared program, shows its name and what the compiler said about it.
- Cards are JPEG at quality 90, 27 to 131 KB. Meta asks for under 600 KB on WhatsApp, and a PNG of a photograph is about a megabyte.

Satori can't read the site's variable WOFF2, so `src/fonts/static/` holds static WOFF instances cut from those same files
with fontTools.
`pageMeta()` (`src/lib/meta.ts`) gives every page its own `og:title`,
description, canonical address and `twitter:card` `summary_large_image`; before, every page inherited the
home's.

## Pages

| path | what it is |
|---|---|
| `/` | the home, above |
| `/play` | the playground, full screen |
| `/p/<code>` | a shared program: the playground opened on it. Share makes these (the program is in the path, compressed), so the server can run the compiler and the link preview shows the program's first error as the CLI prints it, or its first lines and ok. Rendered per request, the card cached at the edge, kept out of search. Old `/play#code=` links still open |
| `/tour`, `/tour/<lesson>` | the tour index and its 25 lessons |
| `/exploits` | opens on "Fix one": a real hack with the line the compiler points to in red, and a button that puts the repair from `docs/exploits/fixed` in and builds it in the reader's browser. Then the exploit benchmark: every file in `docs/exploits`, biggest loss first. A hairline ledger (name, loss in red, year, check), then one case per exploit: the facts and the source beside the error the compiler prints for it, and a try-it link. `sync.mjs` fails the build if the wasm accepts one or refuses it with another check. It ends on what no compiler stops (stolen keys, prices) |
| `/history` | the archive of the Solana language: playground, exploits, checks and tour, as the home once ended |
| `/opinions` | the checks, open: the line each refuses with the wrong part marked, the reason and the way out as the compiler prints them, and a try-it link, three real transcripts, codes 0x1 to 0x6 |
| `/keywords` | the keyword table with search, and how the compiler works |
| `/roadmap` | the whole road in view, one stop to a row: its name, whether it is true, a target or a projection, and its one line. The long lists are closed under the line, the thinking is in drawers below |
| `/docs`, `/benchmarks`, `/research` | the three lists of the library, by group |
| `/docs/<name>`, `/benchmarks/<name>`, `/research/<name>` | a write-up, read |
| `/benchmarks` | one table first: the place of every language on every measure of the race, solid for the top three, clay for tock. A phone shows short names and never scrolls sideways. Then the checks other people wrote, the ones tock loses too, then the model runs |
| `/use` | one shipping rule in four places, and an order the server really prices |
| `/proofs` | the auction with sealed bids and its proof, the Lean replay, the recount, and the kernels that accept the proofs |
| `/built` | opens on the two films tock drew, a still each until a reader presses play. Then how it's built: from `.tock` to the screen, the stack with versions read at build, the design system, the checks, the open files |
| any other path | our own 404 (`not-found.tsx`): the site's header, tokens and theme, and every page as a row |

## Tokens

All colors, type steps, space steps, corners, sizes and durations live in [`tokens/`](tokens), in the
W3C Design Tokens format ([DTCG 2025.10](https://www.designtokens.org/TR/2025.10/), the first stable
version):

| file | what it holds |
|---|---|
| `tock.resolver.json` | the order the others apply in: the base set, then a `theme` modifier (dark, light), then `contrast` (normal, more) |
| `tokens.json` | primitives (the OKLCH palette), the dark theme's semantic colors, type, space, radius, size, duration, easing |
| `light.json` | the light theme: the same semantic names, other values |
| `contrast-more.json` | what changes when the system asks for more contrast |

`npm run tokens` (also run before `dev` and `build`) writes two files from them, both generated, neither
edited by hand:

- `src/app/tokens.css`: the CSS variables. Each semantic color is `light-dark(light, dark)` inside
  `@supports`, with the dark value as the fallback, so a browser without `light-dark()` still gets the dark site.
- `src/lib/tokens.ts`: every variable name as the type `TokenVar`, `v("name")` for a checked `var(--name)`,
  and each theme's colors as sRGB hex for the places CSS can't reach (the share cards, the icons).

The icons come from the same colors through `npm run icons` (above).

The tokens are public at `/tokens/tock.resolver.json` (and its three sets), so any tool or agent can
build on the same values.

### Two layers

- **Primitives** (`palette.*`): OKLCH ramps. A step's number is (1 minus lightness) x 1000, so `gray-855`
  is lightness 0.145, a bigger number is darker, and equal steps look equally far apart, because OKLCH
  lightness is perceptual (the reason Linear moved its themes to LCH).
- **Semantic** (`color.*`): what components use. `surface` (page, raised, sunk, terminal), `text`
  (primary, secondary, tertiary, and the colors that sit on fills), `border`, `accent` (text, fill,
  fill-hover, selection), `state` (error, warning), `syntax` (the editor), `overlay` (tints that work on
  any surface). Components never name a primitive.

### Themes

- **Dark is the look and the default.** Like Linear's marketing site, the site is dark by design.
- **Light** is the brand's light palette (the README header's light colors), for reading in daylight. The
  half-filled circle in the header turns it on and the choice is remembered (`localStorage`
  `tock:theme`). A script in `<head>` applies it before the first paint, so there is no flash.
  Light is Tickerz's paper ground; accent text turns its dark teal (`palette.paper.brand`), because the
  bright teal fails contrast as text on paper; the bright teal stays as the button fill.
- **More contrast** follows the system (`prefers-contrast: more`): secondary and tertiary text move to
  near-primary, borders darken, the error red lightens.
- **Display P3**: `red-290` (failed) is mapped into sRGB as its token value; screens with P3 get its full
  chroma from the token's extension (`@media (color-gamut: p3)`). Everything else already fits sRGB, so
  nothing else changes on a P3 screen.

### Contrast

`scripts/contrast.test.mjs` checks every text color on every surface it sits on, in all four
resolutions (dark, light, and each with more contrast). WCAG 2.2 AA (4.5:1) is the rule. APCA is the
second look, with a floor per job from [APCA in a Nutshell](https://git.apcacontrast.com/documentation/APCA_in_a_Nutshell.html):
Lc 75 for primary text, 60 for body copy, 45 for accent, state and syntax colors, 30 for meta text.
The test prints the lowest pair per color. On Nov 22 2026 the dark theme's secondary text moved from
lightness 0.74 to 0.77 to reach Lc 60 for body copy.

## Type

Geist and Geist Mono (SIL OFL 1.1), self-hosted, variable, cut to Latin (`src/fonts/`, 65 KB for both).
Sans has next/font's metric-matched Arial fallback; the mono fallbacks share Geist Mono's 0.6 em advance,
so lines keep their length while the font loads.

Three roles. **Marcellus** (SIL OFL 1.1, one weight, 14 KB) sets every headline and any number set as large as one: its
letters come from Roman inscriptions, cut with the same flare as the marks. **Geist Sans** is the reading face: body,
navigation, buttons and labels. **Geist Mono** is
for code: code samples, the terminal, the editor, the `tock` wordmark, `--fastest`, file names. Before
Nov 22 2026 mono did every job and the site read as a terminal printout; Vercel's Geist, Bun, Deno and
Biome all keep mono for what you type.

A fluid scale in the manner of [Utopia](https://utopia.fyi/blog/designing-with-fluid-type-scales/): each
step has a size at 320 px and at 1240 px, and `clamp()` moves between them. The three biggest also have
a `fit`, the most of the screen's width they may take (title 11vw, heading 15.5vw, display 30vw), so with
large system text a word still fits on a phone. It never binds at the default text size. Ten steps, named
for their job:

| step | 320 to 1240 px | for |
|---|---|---|
| `--step-label` | 11.5 to 12 | versions, counts, column heads |
| `--step-code` | 12.5 to 13.5 | code, the terminal, the monospace interface |
| `--step-small` | 14 to 15 | notes, tables, the footer |
| `--step-body` | 16 | body text |
| `--step-input` | 16 | every field you type in or pick from on a touch screen, and the keyword search everywhere |
| `--step-lede` | 17 to 19 | the lede, the name in the header |
| `--step-subhead` | 20 to 24 | sections on a page |
| `--step-title` | 32 to 60 | section headings, the statement, lesson titles |
| `--step-heading` | 46 to 112 | the one line that opens a page |
| `--step-display` | 84 to 240 | the next page's name, over its object |
| `--step-amount` | 44 to 112 | a sum lost, on /exploits |

Headings use `text-wrap: balance`; paragraphs and list items use `text-wrap: pretty` (Firefox falls back
to normal wrapping). Numbers that change use `tabular-nums`, and number columns in tables align right. Body copy is held to 56 to 72 characters.

**No zoom on a phone.** iOS Safari zooms the page into a text field under 16 px the moment it gets focus,
and a zoomed page scrolls sideways. So on a touch screen (`pointer: coarse`) every field you type in or
pick from is `--step-input`, 16 px: the editor (and the boot text that stands in for it while it loads),
the example picker and the keyword search. With a mouse the editor stays at `--step-code` and the picker
at `--step-small`. The editor's lines wrap at 16 px as they did before, and its scroller holds anything
that can't wrap, so it never widens the page. Why the pointer and not a width: GitHub's Primer sets its
fields to 16 px only under `@supports (-webkit-touch-callout: none)` (iOS) and goes back to 14 px from
768 px up, which leaves an iPhone on its side (844 to 932 px wide) zooming. The pointer covers every phone
and tablet in either orientation, and it is the media query the 44 px targets already use. The viewport
keeps pinch zoom: no `maximum-scale`, no `user-scalable=no`. `--step-input` never drops under 16 px
(`scripts/tokens.test.mjs`).

## Space and layout

Space steps are multiples of 4 px; the larger ones grow from 320 px to 1240 px (`--space-3xs` 4 px up to
`--space-3xl` 72 to 112 px). One layout primitive in `globals.css`, after Every Layout: `.stack`
(a column with one gap). The how-it-works steps use `subgrid`, so each step's name
and text line up with their neighbours.

Components fit their box, not the viewport: the header and the playground use container queries
(`container: header`, `container: playground`). The header gives way in order (the section links, then
the version, then the word ground and the GitHub label, then the GitHub icon, which is in the footer
too, then the name beside the mark) so it fits at 320 px. Its breakpoints are in em, so they move
with the reader's text size. Long words wrap: the body sets `overflow-wrap: break-word`, so a word longer
than its line (a lesson name, or a word like `transfer_lamports!`) breaks where it
must and nowhere else, and a one-column grid is `minmax(0, 1fr)`, never `auto`, so its longest word can't
widen it. Buttons, the lesson tabs and a chapter's progress meter wrap to a second line before they leave
the screen. On a touch screen its targets are 44 px, so below 400 px its gaps close up: with them, the row
was 17 px too wide at 320 px and a phone widened the page by 1 px to hold it. Nothing scrolls sideways
from 320 px up (`tests/system.spec.ts`), on every page and every lesson with 125%, 150% and 200% system
text (`tests/layout.spec.ts`, which names what sticks out, text included), and on a touch screen at 320, 375, 390 and 430 px no page does, on any route or
lesson, before or after you type, build, switch tabs or pick an example (`tests/phone.spec.ts`). That
test also fails when the phone grows its layout viewport to hold a page, which a plain `scrollWidth`
check misses.

## Copy

Every line earns its place. No all caps anywhere; headings and prose are sentence case. Cut any
sentence that repeats a heading, a label, a count already on screen, or another line on the page, and any
reassurance that only describes the site. Counts, real compiler output, links and the install command
stay. `tests/share.spec.ts` fails if a page renders all-caps text outside code.

## Analytics

Vercel Web Analytics and Speed Insights, on Vercel only (no cookies, nothing to consent to). Events:
`build` (with `ok`), `share`, `example`, `lesson_passed` (with the
lesson), `solution_shown`, `tour_finished`. Both have to be turned on in the Vercel project.

## Color with a job

| color | token | means | where |
|---|---|---|---|
| bone | `accent-*` | it worked, and go | the one button per page, `fn` in the headline, passes, tock's words in the editor, the tour's door |
| red (Tickerz's down) | `state-error` | it didn't | errors, the opinions door |
| amber | `state-warning` | a warning | warnings |
| plain text | `syntax-keyword` | a Rust keyword | keywords stay plain so tock's own words carry the color. No violet: Tickerz has no purple (Nov 6 2026) |

Nothing is colored for decoration. A new color needs a job first.

## Components and states

- `PageHead` (the top of `/tour`, `/opinions`, `/keywords` and the 404), `SecHead`, `HeroProof`, `Icon`, `SiteHeader`, `ReadingFrame`, `Footer` (every reading page; not the playground or a lesson,
  which fill the screen) and the global `.button` (the brand-teal button, the primary action, and `data-quiet` for a second
  way in).
- One tabs primitive (`src/components/Tabs.tsx`) for the playground and the lesson, after the WAI-ARIA
  tabs pattern: one tab in the tab order, arrow keys and Home and End move, each tab names its panel.
- Native elements first: `select`, `button`, `details` where it's enough.
- The editor colors a tock word only where the compiler reads it as one (`program vault {`, `instruction fn`, not a
  field called `unit`), from `WORDS` in `src/dialect.rs` via `sync.mjs`. `tests/dialect.spec.ts` checks it.
- Every control has hover, `:focus-visible` (a 2 px accent outline), active (pressed buttons scale to
  0.97) and disabled. The playground is `aria-busy` and its build button is disabled until the compiler
  and the editor are ready.
- On a touch screen (`pointer: coarse`) every control is at least 44 px tall (`--size-target`), and every
  field is at least 16 px (`--step-input`, under Type).
- While CodeMirror loads, the editor shows the program as plain text laid out like the editor
  (`BootCode`), so the code is the first thing a phone paints.

## Motion

Durations (`--dur-press` 120 ms, `--dur-hover` 150 ms, `--dur-state` 200 ms, `--dur-page` 400 ms) and
easings (`--ease-out`, `--ease-in-out`) are tokens. Back and next in the tour are cross-document
navigations with `@view-transition { navigation: auto }`: the lesson text slides left going forward and
right going back, 56 to 72 px, and the header stays put. Other page loads skip the transition.
An object arrives in 1.1 s (`--dur-arrive`), the words follow, and it comes closer as you scroll past it (a scroll timeline,
where the browser has one). `prefers-reduced-motion` turns every transition and animation off.

## Agents

`/llms.txt` is built from the same `content.json` as the pages: what tock is, every keyword and the
Rust it becomes, the checks, the fixed error codes, a whole program and the tour. The tokens are at
`/tokens/`. This file is the design source of truth.

## Checks

- `npm test`: the generated token files match `tokens/`, the token files have the DTCG shape, every color
  fits sRGB (and P3 where given), no stylesheet or component sets a color, type size, corner, duration or
  space value by hand, every variable read exists and every semantic color is used, `--step-input` is at
  least 16 px, every text pair passes contrast, and every icon matches its drawing.
- `npm run e2e`: the real compiler in the browser, axe in both themes on every page (the 404 included),
  320 px, 44 px targets on a phone, the tabs, the light theme before the first paint, the 404 in the
  site's colors whatever the system says, the home's proofs matching the compiler, the home's height,
  `llms.txt` and the tokens, the icons and the manifest, a 1200 x 630 card and its own `og:title` on every
  page (all 31), and `/built` from the footer. On a touch screen (`tests/phone.spec.ts`): no field under
  16 px on any page at 320 and 390 px, every lesson included; no page wider than the phone at 320, 375, 390
  and 430 px, on load and after you focus the editor, type a line longer than the screen, build, switch
  every tab, open the picker and load every example, or search the keywords. With a mouse, the editor and
  the picker keep their sizes.

## Changes

- **Dec 29 2026, one site**: tock and Labs became one site with five places. Content that sat in closed rows is open, on one ruled sheet with
  tickerz.com's type scale, rhythm and control heights. Every write-up in the repository is a page that makes itself. The scoreboard became Benchmarks.
- **Dec 29 2026, one set of words**: the slang is gone from the language, so the slang/plain switch is gone from the
  playground and the tour. A link or a draft in the old words opens in today's, through the compiler's own rewrite
  (`plain()` in the wasm, `src/lib/plain.ts`). `/opinions` shows the checks instead of the banned moves.
- **Dec 25 2026, one object a page**: every page rebuilt round a carved object, phone first, with the long text closed. Headlines
  are Marcellus, the demos are bone and clay instead of teal, the clay shader is gone, and the menu is the collection.

- **Dec 14 2026, plain words**: the playground and the tour gained a switch between two spellings of the language.
  Removed on Dec 29 2026. On a narrow playground the example picker keeps at least 9rem, and `/play`'s Lean replay link
  takes its own row when they don't fit.

- **Nov 23 2026, large text**: with 200% system text (Android's largest) on a 320 px phone, 30 pages
  scrolled sideways, and three lessons did at 150%: one-word names like `close` didn't fit
  their column, buttons didn't wrap, and the lesson tabs, the playground's buttons and a chapter's meter
  stayed on one row. The layout test checked one lesson and stopped at 150%, so it never saw them. It now
  checks every page and lesson up to 200%, 34 pages at 15 sizes. Making it fit wasn't enough: words broke
  mid-word (`breaki` / `ng`), so the display, heading and title steps gained a `fit`, the most of the
  screen's width they may take (19, 13 and 11vw). It never binds at the default text size on any phone.
  Names break after an underscore (`golden_` / `parachute`, `src/lib/wbr.tsx`), the home's doors stack
  their number above the name, and the skip link hides by its own height, since its edge showed over the
  header. The site's home is https://tock.tickerz.com.
- **Nov 24 2026, tickerz.com's stack**: Tailwind 4, Base UI and lucide-react at tickerz.com's versions; the bar, the
  phone menu, the footer, sections, cards and rows rebuilt with them and with tickerz.com's spacing numbers; a grid
  audit in the e2e suite. Fixed: the old global `.grid` and link underline sat outside any layer and beat utilities.
- **Nov 24 2026, tickerz.com's structure**: the site now follows tickerz.com's grid, bar, phone menu, sections,
  cards, rows, docs frame and footer (see "Structure"), and the home takes the best language sites' order: a split
  hero with the install and a tabbed proof card, four reasons with icons, then sections that lead to their pages.
  The doors and the closing section are gone. Fixed: on a phone the home's tour button and the menu's actions
  wrapped to two lines, and the header pushed the page sideways at 320px with 200% text.
- **Nov 22 2026, no zoom on a phone**: the site scrolled sideways on a phone because iOS Safari zoomed in
  when you tapped the editor (12.6 px) or the example picker (14 px). On a touch screen every field is now
  `--step-input`, a new token at 16 px; a mouse keeps the old sizes. Fixed on the way: at 320 px on a touch
  screen the header's 44 px targets made its row 17 px too wide, and the page came out 321 px. New checks
  in `tests/phone.spec.ts` and `scripts/tokens.test.mjs`.
- **Nov 22 2026, icons, cards and /built**: the `fn` tile is the app icon: `favicon.ico`, an `icon.svg`
  that adapts to a light tab bar, a 180 px `apple-icon`, and a manifest with 192, 512 and maskable 512, all
  from `scripts/icons.mjs` and Geist Mono's outlines. Every page, each lesson included, has its own share
  card from `src/lib/card.tsx`, with real compiler output. `/built` says how it's made, linked from the
  footer. Fixed: every page shared the home's `og:title` and `twitter:title`.
- **Nov 22 2026, the redesign**: a short home (hero, the live compiler on a lit stage, a statement and
  three proofs of real output, four doors, a close) instead of the docs on one page; `/opinions` and
  `/keywords` are their own pages, as the nav already said; Geist Sans for headings and reading, mono only
  for code; color with a job (lime, red, amber, violet); `--step-subhead` and `--weight-heavy`;
  `--step-display` starts at 60 px so the headline fills a phone; the footer on every reading page; our
  own 404, in the site's colors. Fixed: Next's built-in 404 set its own body colors from
  `prefers-color-scheme`, so with the system in light and the site in dark it showed a dark header over a
  white page with a black wordmark.
- **Nov 22 2026**: tokens moved into DTCG JSON with a resolver; a light theme from the brand's light
  palette and a more-contrast mode; the fluid type and space scales; container queries, subgrid and the
  layout primitives; one tabs primitive; 44 px touch targets; fonts cut to Latin; the playground paints
  its program before the editor loads; cross-document slides in the tour; `/llms.txt` and `/tokens/`.
  Fixed on the way: the header overflowed at 320 px, and on phones a lesson's terminal and lib.rs panes
  were 0 px tall.
- **Nov 24 2026, the Tickerz look**: tock lives at tock.tickerz.com and is a Tickerz project, so it
  wears the parent's live system instead of its own. The source was tickerz.com as served (measured in
  a browser: Petrol ground, Geist with 400-weight headlines, teal pill primary, outline pill secondary,
  12 px cards, a plain bar), not Tickerz's DESIGN.md, which still described square corners. Lime and
  violet left the palette (lime is a color other brands own; Tickerz has no purple); the stage light,
  the card's glow and the bar's blur went; buttons, the select and the theme toggle are pills; the
  primary button's APCA floor is Lc 60, the job's floor for a 16 px label, which Tickerz's own button
  (Lc 69.5) clears.
- **Dec 15 2026, direction B, the instrument**: the site read as hand-made, so it moved toward a precise
  instrument. The First contact picture is a three.js scene instead of hand-drawn canvas shells; headlines
  drop to weight 300 (page titles) and 400 (sections); buttons, tabs, selects and icon buttons lose the
  pill for the 4 px control radius, cards go from 12 to 6 px, tags are 4 px, and meters and result bars
  are square. The palette and Geist stay, shared with tickerz.com. Three directions were compared as
  previews (research paper, instrument, editorial) and B was chosen.

## Origin

`/origin` is the experiment itself. Type anything. Two networks invent a mark for each letter when the page opens
(`src/lib/tongue.ts`) and the word is pressed into tablets as large as the window allows. The partner reads it back; a network
that never met them reads nonsense. Then the visitor reads two marks of a language an AI invented, and sees twelve programs
another AI wrote in it. A tablet is black stone while a pair is still learning, or when its program does not work.
A mark is its message: eight bits, eight strokes, each always in the same place (`src/lib/marks.ts`).

## First contact

The World page turns a replay into two family trees. Read the two circles from their centers to their rims.
A fine strand is one actual parent-child link. Surviving branches stay bright. Dots mark mutations.
The two hues come from the accent and the compiler’s string token. The colors name the groups, with
A and B repeated in the labels. They carry no judgment of success. Pressing Make contact connects
the circles at the generation that contains migrants. Rewinding preserves that event.

The scores and controls remain HTML. The canvas is decorative. Shared links and reduced-motion
visits start paused. The score table and all 128 paired runs remain available without animation.
The graph shows every result, including losses. Select any mark for the same seed, migration and
final generation. The tour and compiler remain on the home grid alongside the new primary action.

## Genesis

The split pairs an elementary cellular automaton with a program synthesized from the two agents’ predictions.
Every row in the diagram follows the selected rule. The six controls change the world and program together.
The starting example is generation five of seed ten, chosen for an interpretable bit expression. Visitors
can replay all generations, including regressions. Source bytes, channel bits and task accuracy appear
separately. The human preference exercise starts on request. Both APIs are static and link back to the
same interactive replays. The header collapses when a larger text setting leaves too little room.
