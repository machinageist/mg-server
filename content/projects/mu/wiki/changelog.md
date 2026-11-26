---
title: Changelog
group: Project
order: 2
summary: Every release from 0.1.0 to 0.9.2, and what's unreleased
---

Every notable change, following [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/). Mirrors `CHANGELOG.md`.

## Unreleased {#unreleased}

Changes since 0.9.2, not yet in a release.

### Added {#unreleased-added}

- HTML URL-input pager links can be selected or clicked and followed in mu; relative links and fragments resolve against the page, and Backspace returns
- EPUB prose paragraphs receive a two-column first-line indent, with limited inline `text-indent` and `noindent` class exceptions
- Common shell startup filenames are detected as shell source without requiring an extension

### Changed {#unreleased-changed}

- README and the home guide report the locally measured Linux x86_64 release-mode binary size; the README documents ordered-list marker alignment
- Development guide lists release history through 0.9.2

### Fixed {#unreleased-fixed}

- Standalone linked EPUB images render with their linked labels instead of showing only alt text
- Image downscaling uses area resampling for fractional scale ratios, preserving more source detail

## 0.9.2 · 2026-11-18 {#v0-9-2}

### Fixed {#v0-9-2-fixed}

- Ordered-list item text and wrapped lines stay aligned when numbering crosses a digit boundary

## 0.9.1 · 2026-11-16 {#v0-9-1}

### Fixed {#v0-9-1-fixed}

- Internal EPUB links respond to a plain left-click on their visible label, including styled, wrapped and table labels. Mouse reporting is scoped to books with resolvable links; Backspace restores the departure view, and terminal-managed gestures remain separate
- Book covers and other standalone images retain pixel detail in the pager on direct Kitty/Ghostty terminals, with acknowledged virtual placements, clipped redraws, bounded resource reuse and owned cleanup. Unsupported or rejected graphics fall back to the existing half-block image
- Interactive layout uses whole Unicode grapheme units for wrapping, clipping and hit testing. Clipped wide units, table borders, gutters, padding and the status bar cannot activate an internal link

## 0.9.0 · 2026-11-15 {#v0-9-0}

### Added {#v0-9-0-added}

- OSC 8 hyperlinks for semantic document links, controlled by `--links auto|always|never` (default `auto`). Recognized styled terminals show clickable labels without a redundant URL suffix; other environments retain printed URLs. `always` works independently of `--color never` and `NO_COLOR`. Only validated absolute HTTP(S)/mailto targets qualify, with ASCII URI payloads bounded to 8192 encoded bytes; source, code and data URLs are not auto-linkified
- EPUB chapter navigation in the pager: `Tab` / `Shift-Tab` select internal links, `Enter` follows and `Backspace` returns, including with `--links never` or color off. Relative chapter paths and chapter-scoped fragments resolve to rendered lines through reflow; unresolved targets remain readable but cannot jump. No external opener, network request or invented ZIP-member file URI is used
- Library: explicit `Options.links: bool` defaults to `false`; `present_outlined` returns `Rendered { text, headings, anchors, links }` with `Anchor { id, line, column }` and `NavigationLink { target, label, line, column }` metadata for internal EPUB navigation

### Fixed {#v0-9-0-fixed}

- EPUB fragment IDs with XHTML named character references resolve to equivalent literal or percent-encoded identifiers, preserving identity whitespace and single-pass decoding without fetching DTDs
- Trailing EPUB page-break and table-group anchors bind to following visible content, not preceding text, Unicode whitespace, padding or table borders; anchors with no following content expire at the chapter boundary
- EPUB selection visibly marks the source label and shows a link ordinal so repeated labels remain distinguishable. Initial Tab/Shift-Tab selection prioritizes source positions already visible, including horizontally scrolled tables
- EPUB Backspace history survives window resizing when wrapped table cells change the displayed order of source links. Tab and Shift-Tab still follow the current rendered reading order
- EPUB extraction keeps XML literals, instructions and image alt text from creating markup actions. Hidden IDs, empty chapters and trailing anchors cannot point at unrelated content; ambiguous repaired internal destinations remain inactive

## 0.8.1 · 2026-11-12 {#v0-8-1}

### Fixed {#v0-8-1-fixed}

- Syntax coloring keeps quoted comment markers inside preprocessor directives, respects each language's block-comment nesting and hash-comment rules, and recognizes the existing PowerShell and Scheme boolean constants
- Code highlighting now follows common HTML and EPUB language hints on wrappers and nested `code` elements, with the innermost code language taking precedence. AsciiDoc source languages accept quotes and attribute references, and OPML code blocks use the XML highlighter
- Source URLs use their supported `Content-Type` to choose highlighting, including extensionless URLs. Script highlighting handles a leading UTF-8 BOM and `env` options or assignments; unlabelled document code blocks also use a script's `#!` line
- HTML headings no longer include decorative permalink icons or fragment URLs. Meaningful heading links retain their text and formatting, malformed heading tags recover without swallowing later sections, and hidden headings do not suppress the page title
- Outline labels keep long words intact at every terminal width. Heading metadata no longer requires a second wrapping pass, and plain source output skips unnecessary language lookup

## 0.8.0 · 2026-11-10 {#v0-8-0}

### Added {#v0-8-0-added}

- Syntax highlighting for source files and for fenced code blocks in every document format, including Jupyter code cells. Built-in lexers cover every language mu shows as source code, about 50 in all: the C family, Rust, Go, Python, Ruby, JavaScript and TypeScript, shells, SQL, the JVM and functional languages, config files and diffs. A source file's language comes from its extension or its `#!` line, and a code block's from its info string. Unknown languages stay plain, and output without color is unchanged
- EPUB books (`.epub`) are read as one document: the title and authors, then every chapter in reading order through the HTML presenter, with chapter headings in the outline. Pictures in the book are drawn, and links inside the book show as plain text. The zip is read in-process with size limits; Zip64 and encrypted books are refused. Recognised by `application/epub+zip`, `-f epub`, and the zip's `mimetype` entry in piped input
- PDF (`.pdf`) text is shown as laid out on the page, through poppler's `pdftotext` when it is installed, with a dim `page N` rule between pages and each page in the outline. PDF pages use the full terminal width. Without `pdftotext`, mu says which package to install and exits 1. Recognised by `application/pdf`, `-f pdf`, and `%PDF-` in piped input

## 0.7.0 · 2026-11-09 {#v0-7-0}

### Added {#v0-7-0-added}

- Man pages in roff source are shown as documents: `mu ls.1`, or any `.1` to `.9` page (`.3p`, `.1ssl` too), `.man` or `.mdoc` file. Both the `man` macros (Linux, GNU) and the `mdoc` macros (BSD, macOS) are understood: sections become headings and fill the outline, option lists become terms with indented descriptions, and fonts, escapes, links and examples carry over. Recognised by `text/troff`, `-f man`/`roff`/`mdoc`, and a `.TH` or `.Dd` first request in piped input
- `man ls | mu`: formatted man output, with its backspace overstrikes, shows bold and underline as styles instead of stray characters. Sections and subsections fill the outline and take the heading colors. SGR bold and underline from `groff -T utf8` or `MAN_KEEP_FORMATTING` work too
- Jupyter notebooks (`.ipynb`, nbformat 4) are shown as one document: Markdown cells as prose, code cells as code blocks in the notebook's language with their `In [n]:` count, and outputs below them. Text, errors (with colors removed) and Markdown outputs are shown, and PNG, JPEG and SVG plots are drawn like any other image. Headings fill the outline. Recognised by `application/x-ipynb+json`, `-f ipynb`/`jupyter`/`notebook`, and in piped input. Other notebook versions are shown as JSON

### Fixed {#v0-7-0-fixed}

- Source files (`.c`, `.h`, `.cpp`, `.rs`, `.py`, `.js`, `.go`, `.sh` and about 80 other extensions) are shown verbatim instead of being read as Markdown, which joined lines and ate `*` and `_`. So are piped scripts that start with `#!`. `-f code` (or `-f text`) shows any input verbatim

## 0.6.0 · 2026-11-09 {#v0-6-0}

### Added {#v0-6-0-added}

- Pager: `h`/`l` and `←`/`→` scroll sideways by half a window when lines are wider than the screen, such as wide tables. The status bar shows `col N` while scrolled, and a search scrolls sideways to reach its match
- XML (including plist, SVG source, RSS and Atom) is highlighted, and re-indented two spaces per level when tags balance and no element mixes text with child elements; anything else is shown as written. Recognised by `.xml`, `.plist`, `.svg`, `.rss`, `.atom` and similar, `application/xml`, `text/xml` and `+xml` media types, `-f xml`/`plist`, and an `<?xml` declaration or well-known root in piped input
- CSV and TSV are shown as box-drawn tables: the first row is the header, numeric columns are right-aligned, quoting follows RFC 4180, and a CSV's delimiter (`,` `;` tab `|`) is detected. Tables use the full terminal width, and columns stop shrinking at 10 so wide tables overflow rather than crush. Recognised by `.csv`, `.tsv`, `.tab`, `text/csv`, `text/tab-separated-values`, `-f csv`/`tsv`, and in piped input

## 0.5.0 · 2026-11-09 {#v0-5-0}

### Added {#v0-5-0-added}

- Pager search: `/` and `?` search forward and back, `n` and `N` move between matches with wrap-around, matches are highlighted, and the status bar shows the match count. Lowercase queries ignore case. `Esc` clears the highlighting
- Pager outline: `o` lists the document's headings, starting on the section being read; `Enter` jumps to one and `o`, `q` or `Esc` closes the list. Works for every document format
- `--toc` prints a document's outline (its headings, indented by level) and exits. Works for files, stdin and URLs; data formats print nothing

### Fixed {#v0-5-0-fixed}

- On macOS, resizing the window while paging re-renders at once; it used to wait for the next key press

## 0.4.0 · 2026-11-09 {#v0-4-0}

### Added {#v0-4-0-added}

- `mu <url>` fetches an http(s) URL with the system `curl` and presents it. The format comes from `-f`, then the response `Content-Type`, then the URL path's extension, then the content
- curl-like URL options: `-H`, `-X`, `-d`, `-A`, `-u`, `-k`, `-i` (status and headers as a table, then the body), `-I` (status and headers only), `--timeout`, and `--curl <ARG>` passed straight to curl
- GitHub, GitLab and Gist page URLs are fetched as their raw file; `--no-rewrite` fetches the URL as typed
- Images in a fetched page download by default and resolve against the final URL; `--images` overrides
- An HTTP status of 400 or above still shows the body, then reports `HTTP <code>` and exits 1

## 0.3.0 · 2026-11-09 {#v0-3-0}

### Added {#v0-3-0-added}

- Images: a picture standing alone in a document (HTML `<img>`/`<figure>`, Markdown `![]()` on its own line, RST/AsciiDoc image blocks, Org image links) is drawn in the terminal with its exact aspect ratio and the alt text as a caption. PNG, JPEG, GIF (first frame), WebP and SVG
- Images draw with the Kitty graphics protocol (kitty, Ghostty) or iTerm2 inline images (iTerm2, WezTerm) when printing straight to those terminals, and as 24-bit-color half blocks in the pager and everywhere else
- `--images <auto|fetch|never>`: `auto` loads local files and `data:` URIs, `fetch` also downloads http(s) images with the system `curl`, `never` keeps alt text
- `--base <DIR|URL>` sets where relative image paths resolve; defaults to the input file's folder
- A malformed image that makes a decoder panic shows its alt text instead of ending mu

### Changed {#v0-3-0-changed}

- Library: `Options` gains an `images` field (`ImageOptions`, images off by default) and an `Options::new(width, color)` constructor

## 0.2.0 · 2026-11-09 {#v0-2-0}

### Added {#v0-2-0-added}

- Detects the input format from the file extension, else from the content (including piped stdin), else falls back to Markdown
- `-f`/`--format <NAME>` forces a format; an unknown name is a usage error (exit 2)
- JSON: valid JSON and NDJSON are re-indented and colored; invalid or truncated JSON is colored as written
- AsciiDoc: title and attributes, sections, inline markup and links, lists and checklists, source/listing/quote/example/sidebar blocks, admonitions, tables, images
- HTML: pages from a file or `curl` are shown as documents (headings, paragraphs, lists, quotes, `pre` code, tables, links, images); scripts, styles and the head are hidden and entities decoded
- Org-mode: headings (with `#+TITLE`, TODO keywords and tags), emphasis, links, lists and checkboxes, src/quote/example blocks, admonition blocks, tables and footnotes; drawers and planning lines are hidden
- reStructuredText: titles, inline markup and links, lists, definition and field lists, literal and `code-block` blocks, admonitions, simple and grid tables, images
- YAML: syntax coloring for keys, scalars, comments, anchors, tags and block scalars, with the text left exactly as written
- TOML: syntax coloring for tables, keys, strings (including multi-line), numbers, dates, booleans and comments

### Changed {#v0-2-0-changed}

- Licensed under MIT
- The project and binary are renamed from `mdread` to `mu`

## 0.1.0 · 2026-11-09 {#v0-1-0}

First version, released as `mdread`.

### Added {#v0-1-0-added}

- Markdown renderer for the terminal: CommonMark plus GFM tables, task lists, strikethrough, footnotes and alerts; front matter; word wrap to the terminal width
- `-w`/`--width`, `--color` and `--paging` options; `NO_COLOR` support
- Built-in pager with vi-style and arrow keys, mouse wheel, a status bar, and re-layout on resize
- Control characters in the input are scrubbed so a document cannot drive the terminal
