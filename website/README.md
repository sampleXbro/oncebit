# The Oncebit website

Static pages, made by a small program without dependencies. It needs Node.js 22 or newer and nothing else: no install step, no framework, no other host.

```sh
node website/build.mjs                       # writes website/dist
node --test "website/tests/*.test.mjs"       # checks texts, links, headings, addresses and sizes
python3 -m http.server --directory website/dist   # look at it, after: node website/build.mjs --url http://localhost:8000/
```

| Option of `build.mjs` | Meaning |
| --- | --- |
| `--url https://example.com/` | The address of the site. All links, the sitemap and the canonical addresses follow it. Default: GitHub Pages of this repository. |
| `--out folder` | Another folder. An older build in it is replaced. A folder with other files is refused. |
| `--released` | Shows the pages as after the first release. |

## Where things are

| Place | What it holds |
| --- | --- |
| `content/` | One Markdown file for each inner page. The lines at the top hold the title and the description for search engines. `docs.md`, `docs/commands.md`, `docs/library.md` and `changelog.md` take their text from `docs/lessons.md`, `docs/commands.md`, `docs/library.md` and `CHANGELOG.md` of the repository, so nothing is written twice. |
| `pages/` | The home page. |
| `lib/` | Markdown, code blocks, head, header, footer, sitemap. `site.mjs` holds the names, the menu and `RELEASED`. |
| `styles/`, `scripts/*.js` | Written into each page: the copy buttons, the menu of small screens, the contents list. The pages work without JavaScript. |
| `scripts/scene/` | The 3D scene, see below. `build.mjs` joins the files into `scene.js`. |
| `public/` | Copied as it is: fonts, icons, logo files, share image. |
| `tools/` | Makes the icons and the share image again with a local Chrome: `node website/tools/images.mjs`. Run it after a change of the logo, the headline font or the scene. |

A part between `%before` and `%after` is shown before the first release, a part between `%after` and `%end` after it. **With the first release set `RELEASED` in `lib/site.mjs` to `true`.**

## The 3D scene

2,197 small cubes, the bits, form one shape in each section and fly to the next one. It is our own WebGL2 code without a library, about 12 kB on the wire. The canvas lies above the colours of the sections and below the texts.

- **A stage is a place for a shape:** `<div class="stage" data-shape="logo" data-tone="yellow"></div>` inside an element with the class `yellow`, `ink` or `white`. The bits go to the stage that is nearest to the middle of the window.
- **Shapes:** `logo`, `fail` (a cloud that breaks), `rule` (one block), `open` (a block in slices), `field` (many rules, one stands up), `copies` (one rule, five agents), `merge` (two streams become one), `line` (beside the steps), `lock` (open, because a lesson is advice). An inner page names its shape in the line `shape:`.
- **A new shape** needs a function in `bits.vert`, a line in `SHAPES` in `looks.js`, and a page that uses it.
- **The tests run it** in `tests/scene-world.mjs`, a small stand-in for the browser: start, sleep, wake up, lost context, slow chip. How it looks, only your eyes can check.
- **It stands still on phones and tablets**, to save their battery, until the reader starts it with the button in the menu. The same happens with reduced motion, and after a click on the button. Then each stage gets one finished picture when it comes near (`still.js`), and after that nothing is drawn, also not while the page scrolls. The browser remembers a click. The kind of pointer tells the device (`pointer: coarse`), so a narrow window on a computer still moves. The CSS animations follow the same rule.
- **It must never be in the way.** Bits rest only in a stage, never behind a text. The scene sleeps when nothing of it is in view, and it gets coarser on a slow computer (`pace.js`). Without WebGL2, without a graphics chip, without JavaScript, or when `scene.js` cannot start, the page has the class `flat` and shows the logo as a still picture.

## Write a page

- One page answers one question that people type into a search field. The heading is close to that question.
- Title: 20 to 62 characters. Description: 90 to 160. Both are different on each page. The tests check it.
- Set `updated` only when the text really changes. The sitemap shows it to search engines.
- Outputs in terminal windows are copied from the real program. `cargo test --test pages --test guide` checks that each shown command works in the form of today, and that each shown hook gives its agent an answer.
- A table on a phone has room for two columns. Put the third one into the text of the second.
- `INSTALL` in `lib/site.mjs` holds the install commands of the home page. `install.md` has them too: change both.
- **Write only what is tested or has a source.** Name the source of a statement about another product, and link to it. Three sentences are wrong and must not come back: that a hook shows a rule *before* the edit in Claude Code, that Oncebit is the first or only tool of its kind, and that it saves a measured part of mistakes.

## The logo

A bit, the smallest piece of information, with one bite taken out of its corner: “once bitten”. One small bit stays in the bite. It is what the repository remembers. The dot of the “i” in the name is the same bit.

- **Colours:** ink `#1b1024` and yellow `#ffd21e`. On yellow everything is ink. On white and on ink only the small bit is yellow. No other colours, no gradients, no shadows. The 3D logo of the scene is a stage set, not the logo: do not use pictures of it as one.
- **Size:** with 24 pixels or less use the simple drawing with two teeth (`small` in `lib/brand.mjs`). `favicon.svg` has it.
- **Space:** leave the width of the small bit free on each side.
- Do not turn it, stretch it or draw a line around it.
- Files for others are in `public/brand/`.

## Fonts

[Bricolage Grotesque](https://github.com/ateliertriay/bricolage) for headlines (one weight, 700), [Figtree](https://github.com/erikdkennedy/figtree) for text and [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) for code. All three have the SIL Open Font License, and the license files are next to them. They hold only Latin letters and the signs that the site uses, about 35 kB together. After a new sign in a text look at the page: a missing one is shown in a system font.
