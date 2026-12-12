# Listeners get a page, developers keep the README (L0)

## Why

`README.md` is written for people who build the app: cargo commands, the test
corpus, milestones, known hazards. A listener who follows the repository link
sees a build guide for something they wanted to download and run.

There is no front door. A person searching for the app should get a page with one
download button, what the app does, how to start it, the stations it plays and
the small print about settings and privacy, without a word about Rust.

## What Changes

- `docs/index.html`: a single static page, no scripts and no external fonts or
  styles, at `https://ypyl.github.io/radio2000/` once Pages is on. It carries the
  download button (the latest release), the app's screenshot, six plain-language
  points, the three steps to start, the 27 stations, and the small print: where
  settings live, that nothing is collected, and that the app is free.
- GitHub Pages is set to serve `master` from `/docs`, so the page needs no third
  workflow: a push that touches the folder republishes it.
- `README.md` gains one line at the top pointing a non-developer at the page.
  Everything else in it stays the developer's document.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No behavior changes. The requirement the page
describes is `station-list`'s "The window opens on a station list the app
carries".

## Impact

- `docs/index.html`, new, and one line in `README.md`.
- The repository's Pages setting: source `master`, path `/docs`, public site.
- No code, workflow, dependency or runtime data.

## Routing

0. **Observable behavior.** None in the app; a new static page is published.
1. **Undoable easily.** Delete the folder or turn Pages off; one commit either
   way.
2. **Can a machine prove it correct.** The page is fetched from its address and
   read; its links are read against the release and the repository. Whether it
   reads well to a listener is a human judgement.
3. **Does anything outside depend on it.** The public site address is now a
   destination linked from the README.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
