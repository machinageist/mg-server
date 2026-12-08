# Security patch notes

Reviewed December 8, 2026, at commit `b72ba97`. The changes below address findings from a local review of the Axum server and its locked dependencies. Daybreak denied access for the current workspace, so no cloud scan ran. The live Caddy and Cloudflare configuration was outside the review.

## Server findings

| Priority | Finding | Implemented change |
| --- | --- | --- |
| Medium | **Unbounded route metrics.** Rejected requests to dynamic routes could retain arbitrary raw paths as keys in the in-memory hit map. | [Vitals middleware](../src/middleware/vitals.rs) counts successful responses and redirects under Axum's matched route templates. |
| Medium | **Search rebuilt the corpus for each nonblank query.** Synchronous disk reads and parsing tied up Tokio workers. | The [search handler](../src/handlers/search.rs) shares a 30-second snapshot. The first nonblank query after expiry triggers a rebuild on a blocking worker, and concurrent requests share the replacement. Content changes may take up to 30 seconds plus rebuild time to appear in search. |
| Medium, deployment-dependent | **The rate limiter accepted forwarded identity without checking the peer.** Its keyed state also retained stale buckets. | The [limiter](../src/middleware/rate_limit.rs) defaults to the socket peer's address and accepts a single forwarded IP only from the configured peer. The server prunes stale buckets every minute. See the [deployment configuration](../README.md#deployment) for the required proxy trust boundary. |
| Low | **Malformed legacy wiki slugs could panic during redirect construction.** | The [redirect handler](../src/handlers/wiki.rs#L427) validates the slug, returns 404 for malformed values, and preserves 308 redirects for valid values. |

## Dependency findings

- Raised the minimum and locked version of `serde_json` to `1.0.157` to address three deserialization advisories. The reviewed runtime routes serialize the status response and accept query strings or URL-encoded forms. No inbound JSON deserialization path was identified. [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html) · [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) · [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html)
- Two maintenance warnings remain. `basic-toml 0.1.10` comes from Askama's derive crate at build time. Track its removal with the Askama upgrade. `chrono 0.4.45` parses and renders content dates. A date-library migration should verify frontmatter parsing, date ordering, and rendered formats. [RUSTSEC-2026-0374](https://rustsec.org/advisories/RUSTSEC-2026-0374.html) · [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)

## Verification

- The test suite passed with regression coverage for route metrics, legacy redirects, proxy header trust, and concurrent search index requests.
- The audit found zero vulnerabilities across 165 locked dependencies using the cached RustSec database at revision `35cac1c5`, dated December 8, 2026. The local crates.io index could not be opened because its cache lock was inaccessible.
- Live proxy behavior and load performance remain unverified.
