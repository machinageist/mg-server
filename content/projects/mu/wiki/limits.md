---
title: Limits & performance
group: Project
order: 3
summary: What mu doesn't do yet, and how fast it is
---

What mu deliberately leaves out, what it doesn't do yet, and how fast it is.

## Known limits {#known-limits}

### Rendering {#limits-rendering}

- Syntax highlighting is lexical, from small built-in lexers, with no grammar: heredocs, string interpolation and regex literals aren't picked out, and a name's role is guessed from its spelling. Code blocks and source files in an unknown language stay plain.
- Vue and Svelte source uses the XML/HTML highlighter for markup; embedded JavaScript and CSS do not get separate language lexing. PDF page text, table cells and unlabelled prose are not guessed to be source code.
- External hyperlink activation requires an OSC 8-capable terminal. [Auto detection](/wiki/usage#links) is conservative: unknown environments and multiplexer paths retain printed URLs. `--links always` overrides detection, but cannot add support to the destination terminal.
- Only validated absolute HTTP(S)/mailto document links emit OSC 8, with URI payloads bounded to 8192 encoded bytes. Outside URL-input pager navigation, relative links outside EPUB stay non-actionable; local files and unsupported/unsafe targets also stay non-actionable; source/code/data URLs are not auto-linkified.
- URI authority validation is structural, not DNS/IDNA or mailbox verification. Scoped IPv6 and IPvFuture literals conservatively retain printed fallback, as do destinations containing a replacement character after parser/UTF-8 repair.
- Definition lists, math and wiki links aren't enabled in Markdown; they render as plain text.
- A table with too many columns to fit at 3 columns each (10 for CSV and TSV) overflows the width rather than becoming unreadable. The pager scrolls it sideways.
- Very deep nesting stops shrinking content below 16 columns and overflows instead.

### Formats {#limits-formats}

- The non-Markdown parsers cover the subset real READMEs and pages use, not the full specs: no table cell spans (HTML, RST, AsciiDoc), no RST line blocks or letter/roman enumerators, no AsciiDoc footnotes, and one header row per Org table.
- YAML and TOML are colored, never reformatted. JSON nested deeper than 256 levels is colored as written rather than re-indented.
- XML is re-indented only when its tags balance and no element mixes text with child elements; otherwise it's colored as written. Binary plists (`bplist00`) aren't decoded.
- TSV has no quoting: every tab splits a field. CSV quoting follows RFC 4180.
- EPUB: no general CSS cascade or stylesheet support, fixed-layout or DRM-protected books, and an unpacked book folder must be zipped first. PDF: text only, with no pictures or bookmarks, and nothing at all without `pdftotext`.
- Data formats, source code and tables have no headings, so the outline and `--toc` are empty for them.
- Content detection reads the first 8 KB. Short or unusual inputs may be shown as Markdown; use `-f`.

### Pager, images and URLs {#limits-other}

- Pager search is a literal substring match, not a regular expression, and a match never spans two lines.
- EPUB chapter links use [pager keyboard or plain left-click navigation](/wiki/pager#chapter-links), not invented ZIP-member file URIs. Missing chapters, missing or hidden fragments and unresolved targets stay non-jumpable; external EPUB links use the terminal's OSC 8 support instead.
- Images: no EXIF orientation for JPEGs, no animated GIFs, no SVG text, and no images inline within a line of text.
- URLs: no caching between runs, and charsets other than UTF-8 are shown with replacement characters. A repository's front page is fetched as HTML; point at the README's blob URL instead.

## Performance {#performance}

Measured 2026-11-09 on a 12-core Linux box under background load, so treat these as rough:

| Input | Time |
|---|---|
| 7 KB README | ≈2 ms per run over a `cat` baseline (process start dominates). `bat` on the same file takes ≈120 ms |
| 9 MB corpus (909 real crate READMEs and CHANGELOGs) | ≈0.25–0.35 s, ≈26–40 MB/s |
| Parser alone on the same corpus | ≈60–100 MB/s |
| 5.7 MB minified JSON, re-indented and colored (Apple Silicon Mac) | ≈0.3 s |

Layout roughly doubles the parse cost. There's headroom there if throughput on multi-megabyte files ever matters. For normal documents, the run time is process start.
