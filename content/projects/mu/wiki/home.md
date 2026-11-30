---
title: Read docs and data without leaving the terminal
group: Guide
order: 0
summary: mu is the markup/markdown utility. It reads a file, stdin or a URL, works out the format, and prints styled, wrapped output for Markdown, HTML, reStructuredText, Org, AsciiDoc, man pages, Jupyter notebooks, EPUB books, PDF, JSON, YAML, TOML, XML, CSV and TSV, and shows source code as written.
---

```term notes.md — mu --links never
<m>Release notes</m>
<m>═════════════</m>

mu draws <y>headings</y>, lists, quotes, tables and code
frames straight in your terminal.

<bl>Highlights</bl>
<bl>──────────</bl>

• Eleven formats, from Markdown to CSV
• Built-in pager with search, no <y>less</y> needed
☑ Images drawn in the terminal

<g>│</g> <g>Tip</g>
<g>│</g> Pipe anything in: <y>curl -s … | mu</y>

See <b>the docs</b> <d>(https://github.com/machinageist/mu)</d>.
```

## What it does {#features}

- **Documents** in Markdown, HTML, reStructuredText, Org and AsciiDoc get headings, lists, quotes, tables, framed code blocks and links, all from one shared layout engine.
- **Data** in JSON, YAML, TOML and XML gets token coloring. Valid JSON is re-indented as well, and so is XML whose structure allows it, including plists, SVG source and RSS or Atom feeds.
- **Tables** in CSV and TSV are drawn with box borders, a header row and right-aligned numbers. A CSV's delimiter is detected.
- **Source code** is shown verbatim, line for line, rather than read as Markdown.
- **Books and papers.** An EPUB reads as one document with its pictures and [keyboard chapter links](/wiki/pager#chapter-links), and a PDF shows its text as laid out on the page, through poppler's `pdftotext`.
- **URLs** are fetched with the system `curl` and presented like files. GitHub, GitLab and Gist page URLs become their raw files.
- **Links** use OSC 8 for eligible absolute HTTP(S)/mailto document targets on recognized styled terminals, with printed URLs as fallback. [The link policy](/wiki/usage#links) is controlled by `--links auto|always|never`; EPUB chapter jumps work even with `--links never` or color off.
- **Images** standing alone in a document are drawn in the terminal with an exact aspect ratio.
- **A pager is built in.** Documents taller than the screen open in it automatically. It searches with `/` and `?`, lists headings with `o`, and scrolls wide tables sideways with `h` and `l`.
- **Outlines.** `mu --toc FILE` prints a document's headings, indented by level.
- **It's small.** A locally built Linux x86_64 0.9.2 release-mode binary is 3.36 MB (3,358,480 bytes); size varies by platform and build. No config file is required. A typical README renders in about 2 ms over process start.
- **Untrusted input.** mu replaces control characters in documents before showing them. See [Safety](/wiki/safety) for what it does and doesn't cover.

## Install {#install}

Download a source snapshot or the Linux binary directly below. Both come from commit `7b08740` after release 0.9.2; the executable reports version 0.9.2. [SHA-256 checksums](https://machinageist.dev/static/downloads/mu/7b08740/SHA256SUMS) are available for both archives.

- [Download source (.tar.gz)](https://machinageist.dev/static/downloads/mu/7b08740/mu-source-7b08740.tar.gz)
- [Download Linux x86-64 binary (.tar.gz)](https://machinageist.dev/static/downloads/mu/7b08740/mu-7b08740-x86_64-unknown-linux-musl.tar.gz)

### Build and install from source

Install a current stable Rust toolchain and Cargo first, then download and build the source on Linux or macOS. This snapshot was checked with Rust 1.100.1; Rust 1.85 is not sufficient.

```sh
curl -fLO https://machinageist.dev/static/downloads/mu/7b08740/mu-source-7b08740.tar.gz
tar -xzf mu-source-7b08740.tar.gz
cd mu-0.9.2-7b08740
cargo install --locked --path .
```

Cargo downloads the required Rust dependencies from crates.io. Add `~/.cargo/bin` to your `PATH` if it is not already there.

### Prebuilt Linux binary

For 64-bit x86 Linux, download the statically linked binary and install it for your user:

```sh
curl -fLO https://machinageist.dev/static/downloads/mu/7b08740/mu-7b08740-x86_64-unknown-linux-musl.tar.gz
tar -xzf mu-7b08740-x86_64-unknown-linux-musl.tar.gz
mkdir -p ~/.local/bin
install -m 755 mu ~/.local/bin/mu
```

Add `~/.local/bin` to your `PATH` if needed. A prebuilt macOS binary is not available yet; build from source above.

### Install from Git

Alternatively, install the current main branch from the [mu GitHub repository](https://github.com/machinageist/mu):

```sh
cargo install --git https://github.com/machinageist/mu
# or, from a checkout
cargo install --path .
```

Runs on Linux and macOS, where the terminal width comes from the `TIOCGWINSZ` ioctl. Opening URLs and fetching remote images needs `curl` on the `PATH`.

## Quick start {#quick-start}

```sh
mu README.md
mu https://example.com/                    # HTML, with its images
mu https://api.github.com/repos/rust-lang/rust   # JSON, re-indented
mu https://github.com/machinageist/mu/blob/main/README.md   # the raw file, not the page
mu -I https://example.com/                 # response headers as a table
curl -s https://example.com/doc.md | mu    # pipes still work
mu Cargo.toml
mu data.csv                                # a box-drawn table
mu Info.plist                              # XML, re-indented
mu --toc README.md                         # just the headings
mu -f rst < docs/index.txt
mu -w 72 notes.org
mu --images fetch page.html                # also download remote images
mu --paging never CHANGELOG.md | grep -i fix
```
