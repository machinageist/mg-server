# Standalone learning interactives: proposed specification

Status: **planning only; review required before implementation**. No routes or widgets in this document are claimed to exist. This is a public-safe design note, not authorization to build, deploy, or commit.

## Decisions and proposals

**User-approved direction:** small standalone interactives spanning networking, systems, and hardware; begin with a two-input AND/OR/XOR logic gate explorer with truth table and explanation, usable with keyboard, text, and JavaScript disabled. A half-adder is the natural second interactive.

**Proposed, not approved:** make an IPv4 bit/mask explorer the third interactive. It bridges gate-level AND and networking; it is an explorer rather than a replacement for the existing subnetting drill. Proposed control details, default values, URLs, and sequencing below are design defaults for review, not additional user decisions. Each widget stands alone; the later ones do not require earlier ones to be built or visited. Suggested order is gates, half-adder, then IPv4 if selected.

## Current site and integration boundary

The Axum router in `src/router.rs` exposes `/study` and the existing GET/POST `/study/drills/subnetting`; `templates/study_index.html` links to that drill. `src/handlers/study.rs`, `src/models/drill.rs`, and the drill templates demonstrate server-rendered learning and test patterns. The published-content workflow and heading targets must be checked against the current checkout when implementing: `content/pages/ipv4-addressing.md` and `content/pages/subnetting.md` contain relevant binary, mask, and CIDR sections. Existing worktree changes are not part of this proposal.

The prior `docs/plans/interactive-learning-ADR.md` calls for normal forms, no-JS operation, published teaching citations, and reviewed instructional copy. Its subnetting generator deliberately limits ordinary host calculations to /8–/30; do not reuse that limitation or its host-count assumptions for this explorer's edge prefixes. The prior plan is context, not evidence that these widgets exist or that this specification is approved.

Suggested dedicated routes are `/study/explorers/logic-gates`, `/study/explorers/half-adder`, and `/study/explorers/ipv4`; these are placeholders subject to review and route collision checks. Link each shipped widget from `/study`; link relevant published `/learn` pages only after verifying destinations and rendered heading IDs. The gate and adder must remain understandable even if no published gate lesson exists; do not invent a citation or publish lesson prose to satisfy one. Resolve a suitable reviewed source/citation or explicitly review an exception before shipping.

## Shared interaction contract

- Each page has a short purpose, labeled inputs, an explicit submit/update button, a textual result, and an explanation. A regular server-rendered form produces the full result with JavaScript disabled. Initial GET shows a useful default state. Invalid or missing submitted values produce a clear inline error, retain safe entered values, and never show stale or fabricated output; a corrected submission works.
- Proposed optional same-origin JavaScript may update results without a page reload, but must use the same rules and preserve the form fallback. It adds no exclusive behavior. No user accounts, telemetry, persistence, or server-side learner state; calculations use submitted values only.
- Use native labels, fieldsets and legends where appropriate, logical tab order, visible focus, and operable keyboard controls. Results and diagrams must be understandable as text without color, animation, pointer input, or visual interpretation. Mark up truth tables with proper headers. Provide a suitably announced changed result for enhancement without repeated or disruptive announcements. Test screen-reader behavior rather than assuming ARIA alone suffices. Respect reduced motion and narrow viewports; no motion is necessary.
- Preserve the actual policy in `src/middleware/security_headers.rs`: `script-src 'self'`, `style-src 'self'`, `form-action 'self'`, and the other existing directives. No inline scripts, event handlers, style attributes, CDN, remote assets, or CSP relaxation. Optional scripts and styles are local external assets following existing versioning conventions. Escape all reflected input; constrain input lengths and reject invalid values server-side, even if client-side checks exist.
- Instructional wording and any teaching citations require owner review before publication, consistent with the earlier interactive-learning plan. No new lesson or quiz content is authorized here.

## 1. Logic gate explorer

**Goal:** show how a gate transforms two binary inputs. Proposed default: AND with A=0 and B=0. Select AND, OR, or XOR and independently choose A and B as 0 or 1. On submission, show the selected gate, A, B, output, and a plain-language explanation of why that output follows. Show all four input combinations in a labeled truth table for the selected gate, identifying the current row in text as well as any visual highlighting. An optional diagram must have equivalent textual meaning.

| A | B | AND | OR | XOR |
|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 |
| 0 | 1 | 0 | 1 | 1 |
| 1 | 0 | 0 | 1 | 1 |
| 1 | 1 | 1 | 1 | 0 |

**Acceptance:** all 12 gate/input combinations match the table; OR is inclusive and XOR is 1 exactly when inputs differ. Changing either input or gate and submitting updates the result, current row, and explanation consistently, including without JS. Unsupported gate or nonbinary input is rejected rather than coerced.

## 2. Half-adder

**Goal:** connect the gate explorer to one-bit addition without requiring a visit to it. Proposed default A=0, B=0. Two binary inputs and submit produce separately labeled sum and carry, an explanation that sum = A XOR B and carry = A AND B, and a complete four-row truth table with the active row identified in text. Explain that `1 + 1` produces sum 0 and carry 1 (binary `10`), not decimal ten.

| A | B | Sum | Carry |
|---|---|---|---|
| 0 | 0 | 0 | 0 |
| 0 | 1 | 1 | 0 |
| 1 | 0 | 1 | 0 |
| 1 | 1 | 0 | 1 |

**Acceptance:** all four combinations match the table and `A + B = sum + 2 × carry`; invalid binary input is rejected. Both outputs and their explanation remain available in text and without JavaScript. No carry-in or full-adder behavior is implied.

## 3. IPv4 bit/mask explorer — proposed selection

**Goal:** show the bitwise AND connection between a dotted-decimal address and its CIDR mask. Proposed defaults: `192.0.2.130` and `/24` (documentation address). Accept exactly four decimal octets in 0–255 and a decimal prefix from 0 through 32, optionally preceded by `/`; reject empty, extra components, signs, non-decimal values, out-of-range values, and non-integer prefixes. Specify leading-zero handling explicitly at implementation review; proposed default is reject padded octets to avoid octal ambiguity, with a helpful message. Bound text lengths before parsing.

Show address, prefix and derived dotted mask; show each as four zero-padded 8-bit groups; show the bitwise AND and resulting network address, with a textual explanation of network versus host bits. Show the upper address of the block, labeled as the directed-broadcast address only where that interpretation is appropriate. Do not imply every numerical address is assignable or usable in every network. If host ranges/counts are shown, distinguish mathematical block size from operationally usable endpoints and describe assumptions explicitly.

**Edge contract:** /0 has mask `0.0.0.0`, network `0.0.0.0`, upper address `255.255.255.255`, and 2^32 addresses; use arithmetic wide enough for that count and avoid shifts by the integer width. /32 has mask `255.255.255.255`, one address and no separate directed broadcast or conventional host range. /31 has two addresses; on point-to-point links both may be endpoints under RFC 3021, so do not subtract network and broadcast as ordinary unusable hosts or assert that all /31 networks have two usable hosts in every context. For /0–/30 the upper address is the conventional directed broadcast in a broadcast-capable subnet, subject to context; any ordinary usable-host count assumes that conventional model and is not a universal assignment claim.

**Acceptance examples:** `192.0.2.130/24` gives mask `255.255.255.0`, network `192.0.2.0`, upper `192.0.2.255`; `192.0.2.130/31` gives network `.130`, upper `.131`, with the point-to-point qualification; `192.0.2.130/32` gives network and upper `192.0.2.130`, with no separate broadcast. Show all 32 bits even at /0 and /32, and keep input, bit groups, and result in agreement. Invalid input yields an actionable error, never a partial calculation.

## Verification gate for any future implementation

1. Unit tests exhaust all gate and half-adder rows and validate invalid values; test the arithmetic relation above. For IPv4, cover every prefix /0–/32 against an independent reference calculation, boundary addresses, non-octet-aligned prefixes, the three examples and edge semantics; test malformed, oversized and out-of-range inputs. Test JS/server parity for representative and edge inputs if enhancement is added.
2. Route/integration tests exercise initial GET, valid and invalid form submissions, rendered text and truth tables, escaping, response security headers, and preservation of existing routes. Test that each cited heading resolves on a published page. Verify no external resource or CSP exception is introduced.
3. Browser checks with JavaScript disabled and enabled: complete each interaction by keyboard alone, inspect focus and announced result with a screen reader, verify text-only meaning, zoom/reflow and narrow viewport, and verify no color-only information. Confirm the no-JS result is the same as the enhanced result.
4. Run repository quality gates `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --all-targets`; report actual results and pre-existing failures separately. Review teaching copy, proposed routes, and the third-widget selection with the owner before shipping.

## Explicit non-goals and open decisions

No implementation in this planning change; no redesign, accounts, progress tracking, external APIs, new dependencies, full circuit simulator, full adder, IPv6 calculator, or replacement of the existing drill. Open for owner review: third-widget selection, final routes/discovery, copy and citations for gates/adder, IPv4 leading-zero policy and whether optional host-range display adds value. Approval of this document and a separate implementation request are required before building.
