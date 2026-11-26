---
title: Development
group: Project
order: 1
summary: Tests, commits, versioning and releases
---

How to build and test mu, and the rules every change and release follows.

## Build and test {#build}

```sh
cargo test --release
cargo clippy --all-targets
cargo run --release -- -w 60 tests/fixtures/kitchen-sink.md
```

Every commit must pass this gate:

```sh
cargo fmt --check && cargo test --release && cargo clippy --all-targets -- -D warnings
```

Building a checkout does not replace the `mu` already on `PATH`. After verification, update a source installation explicitly:

```sh
cargo install --path . --force
command -v mu
mu --help
```

Between releases, the checkout and an older installed executable can report the same version. Use `target/release/mu` to test the checkout directly, or reinstall before testing new behavior through `mu` on `PATH`.

## Test suite {#tests}

| File | Covers |
|---|---|
| `tests/render.rs` | Exact output for each Markdown construct, plus invariants swept across widths 30–120 |
| `tests/html.rs`, `rst.rs`, `org.rs`, `asciidoc.rs` | One file per document format, with exact-output cases |
| `tests/json.rs`, `yaml.rs`, `toml.rs`, `xml.rs` | One file per data format |
| `tests/csv.rs` | CSV and TSV tables, including the 10-column floor and overflow |
| `tests/code.rs` | Source files shown verbatim, never read as Markdown |
| `tests/man.rs` | Man pages with `man` and `mdoc` macros, exact output and the outline |
| `tests/jupyter.rs` | Notebooks: cells, every kind of output, the outline and the JSON fallback |
| `tests/epub.rs` | Books zipped from parts by the test: spine order, metadata, images, the outline, chapter-scoped paths/fragments, unresolved targets, file and stdin |
| `tests/pdf.rs` | A hand-written two-page PDF through `pdftotext`, skipped without it, plus the missing-tool error |
| `tests/outline.rs` | Recorded headings point at the lines that show them, in every document format and across widths |
| `tests/sniff.rs` | Sniffs every fixture against every format, so one format's rule can't quietly claim another's files |
| `tests/cli_detect.rs` | `--format` through the CLI, and unknown names rejected |
| `tests/images.rs` | Image loading, fitting and fallbacks |
| `tests/links.rs` | Public hyperlink rendering, label/fallback behavior and internal EPUB navigation metadata |
| `tests/links_cli.rs` | Real CLI flag parsing, forced/disabled hyperlinks and color/environment independence |
| `tests/links_anchor_lifecycle.rs` | Actual ZIP extraction and deferred identities through inline/raw content, table groups, images and chapter boundaries |
| `tests/links_entities.rs` | XHTML named/numeric character references, equivalent Unicode/URI identities and single-pass decoding at actual ZIP boundaries |
| `tests/url.rs` | URL fetching, run against a local server |
| `src/pager/` unit tests | Key decoding, scroll clamping, search, the outline, internal navigation, OSC 8-aware sideways cutting, resize behaviour and the status bar |
| `tests/pager_pty.rs` | The real pager in a pseudo-terminal: resizing, search, the outline, sideways scrolling, OSC 8 policy/cleanup, EPUB chapter jumps and return history when table links reorder during reflow |

The invariant sweeps check that no line exceeds the width, that color output with SGR stripped equals plain output at a fixed hyperlink policy, that every styled line resets before its newline, and that no control character from the input reaches the output. Hyperlink regressions cover label/fallback behavior, navigation metadata and OSC 8 state through paging. CLI subprocesses and PTYs prove emitted bytes and pager behavior, not whether a desktop emulator activates a mouse click. See [Safety & invariants](/wiki/safety#invariants).

Fixtures live in `tests/fixtures/`: `kitchen-sink.md`, one or more `sample.*` per format (`sample.plist` and `sample.rss` for XML, `sample.c` and `sample.sh` for source code, `sample.pdf` for PDF), and `images/`. The zip reader and EPUB converter have unit tests in `src/book/`.

## Specs and plans {#workflow}

```text
FEATURE/FEATURE_SPEC.md              long-lived behaviour and invariants
AGENTS/changes/<id>/SPEC.md          desired outcome, acceptance criteria
AGENTS/changes/<id>/PLAN.md          atomic tasks and verification
```

Past changes: `multi-format` (0.2.0), `images` (0.3.0), `url-input` (0.4.0), `pager-navigation` (0.5.0), `data-inputs` (0.6.0), `document-inputs` (0.7.0), books/PDF/highlighting (0.8.0), highlighting/HTML fixes (0.8.1), links (0.9.0), pager images and mouse link following (0.9.1), and ordered-list alignment (0.9.2). The agreed order of releases up to 1.0 is in `FEATURE/ROADMAP.md`. When behaviour ships, `FEATURE_SPEC.md` is updated so it always describes the current state.

## Commits {#commits}

- One logical change per commit, and the test suite passes at every commit.
- Subject line: imperative, capitalised, no period, ≤ 72 chars, e.g. “Add HTML presenter”.
- Body: explain why when it isn't obvious.
- Feature branches merge with `--no-ff` and a descriptive message (“Merge HTML presenter”), so each feature reads as one unit in `git log --first-parent`.
- Every user-visible change adds a line under `## Unreleased` in `CHANGELOG.md` in the same commit or merge. Write for the user of the tool, not the code: “JSON input is re-indented”, not “add json.rs”. Internal-only changes get no entry.

## Wiki pages {#wiki}

These pages live in the mu repository as `docs/wiki/<slug>.md`, and the wiki serves them from a pinned commit, so a feature and its documentation change together.

- Every user-visible change also updates the pages in `docs/wiki/` it affects, in the same commit or merge that adds its `CHANGELOG.md` line.
- Each page keeps its front matter (`title`, `group`, `order`, `summary`) and its slug, so links stay stable.
- `scripts/check-docs.sh [BASE]` fails when `CHANGELOG.md` changed since `BASE` (default: the latest `v*` tag) but nothing under `docs/wiki/` did. It counts uncommitted changes too, so it can run before a commit.

## Versioning {#versioning}

[Semantic Versioning 2.0.0](https://semver.org). The version lives in one place, `Cargo.toml`, and `mu --version` prints it. While mu is below 1.0:

| Change | Bump | Example |
|---|---|---|
| Breaking: a removed or renamed flag, binary or library API, or an exit-code meaning | MINOR | 0.2.0 → 0.3.0 |
| New feature: a format, flag or pager key | MINOR | 0.2.0 → 0.3.0 |
| Bug fix, performance, docs or internal refactor | PATCH | 0.2.0 → 0.2.1 |

From 1.0 on, breaking changes bump MAJOR and features bump MINOR. 1.0 means the CLI flags, exit codes and `mu::{render, present, Format, Options}` are stable.

## Releasing {#releasing}

1. Make sure the commit gate passes.
2. Make sure `scripts/check-docs.sh` passes, so the wiki covers everything in `Unreleased`.
3. Choose the bump from the table above, using the largest change in `Unreleased`.
4. Set `version` in `Cargo.toml` and run `cargo build` so `Cargo.lock` updates.
5. In `CHANGELOG.md`, rename `Unreleased` to `X.Y.Z - YYYY-MM-DD` and open a fresh empty `Unreleased` above it.
6. Commit as `Release X.Y.Z`, with nothing else in that commit.
7. Tag it: `git tag -a vX.Y.Z -m "mu X.Y.Z"`.
8. Check that `cargo run --release -- --version` prints `mu X.Y.Z`.
9. Push the commit and tag: `git push origin main --follow-tags`.
10. Publish a GitHub release from the tag, with that version's changelog section as its notes: `gh release create vX.Y.Z --title "mu X.Y.Z" --notes-file <section>`.

> [!NOTE]
> `v0.1.0` predates this process. It marks the last commit released as `mdread`, so it has no `Release` commit and no `CHANGELOG.md` in its tree. Every tag from `v0.2.0` on points at its `Release X.Y.Z` commit.
