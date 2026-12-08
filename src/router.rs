// Author:      machinageist
// Date:        2026-04
// Description: Single source of truth for all URL routes and middleware ordering.
//              Builds and returns the complete Axum Router that main.rs hands to
//              the server. Every URL the site responds to is defined here.
//              Middleware layers are applied in reverse-stack order on the way in
//              and forward order on the way out — TraceLayer sees every request
//              first and last, security_headers stamps every outgoing response.
//
// Notes:       Route matching is top-down. More specific routes first.
//              :slug matches exactly one path segment — /blog/foo/bar won't match.
//              ServeDir sanitizes paths automatically — traversal attempts return 404.
//              Rate limiter is built here and captured by closure into the layer.
//              axum::middleware aliased to `mw` — avoids collision with our own
//              `middleware` module which occupies the same name in scope.

use crate::errors;
use crate::handlers::{blog, glossary, labs, pages, search, status, study, well_known, wiki};
use crate::middleware::rate_limit::{SharedRateLimiter, rate_limit};
use crate::middleware::security_headers::add_security_headers;
use crate::middleware::vitals;
use crate::state::AppState;
use axum::middleware as mw;
use axum::{Router, routing::get};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use std::net::IpAddr;

#[cfg(test)]
pub fn build(state: AppState) -> Router {
    build_with_rate_limit(state, crate::middleware::rate_limit::build_limiter(), None)
}

pub fn build_with_rate_limit(
    state: AppState,
    limiter: SharedRateLimiter,
    trusted_proxy: Option<IpAddr>,
) -> Router {
    // -----------------------------------------------------------------------
    // Routes — URL pattern to handler function mappings
    // -----------------------------------------------------------------------
    Router::new()
        .route("/", get(pages::home))
        .route("/about", get(pages::about))
        .route("/disclosures", get(pages::disclosures))
        .route("/terms", get(pages::terms))
        .route("/portfolio", get(pages::portfolio))
        .route("/portfolio/:slug", get(pages::project_page))
        .route("/labs", get(labs::labs))
        .route("/labs/:slug", get(labs::lab_page))
        .route("/study", get(study::index))
        // More specific first — /study/cards/:slug must not be shadowed
        .route(
            "/study/drills/subnetting",
            get(study::subnetting_drill).post(study::grade_subnetting_drill),
        )
        .route(
            "/study/explorers/logic-gates",
            get(study::logic_gates)
                .post(study::evaluate_logic_gates)
                .layer(axum::extract::DefaultBodyLimit::max(1024)),
        )
        .route("/study/cards/:slug", get(study::cards))
        .route(
            "/study/pbq/:slug",
            get(study::scenario_page).post(study::grade_scenario),
        )
        .route("/study/:slug", get(study::quiz).post(study::grade))
        .route("/glossary", get(glossary::landing))
        .route("/glossary/terms", get(glossary::terms))
        .route("/glossary/commands", get(glossary::commands))
        .route("/blog", get(blog::list))
        .route("/search", get(search::search))
        .route("/learn", get(wiki::index))
        .route("/learn/:slug", get(wiki::page))
        // /wiki is the pre-rename URL — keep old links and bookmarks working
        .route("/wiki", get(wiki::redirect_index))
        .route("/wiki/:slug", get(wiki::redirect_page))
        // Capture :slug as a single path segment, passed to handler as Path<String>
        .route("/blog/:slug", get(blog::post))
        // Process vitals — human page and the JSON the /tty terminal consumes
        .route("/status", get(status::page))
        .route("/status.json", get(status::json))
        // RFC 9116 security disclosure contact. Serve both the canonical
        // well-known URL and root fallback for scanners that check either path.
        .route("/.well-known/security.txt", get(well_known::security_txt))
        .route("/security.txt", get(well_known::security_txt))
        // Explicit crawler policy for AI bots that ignore Cloudflare's content signals
        .route("/robots.txt", get(well_known::robots_txt))
        // Map /static/* URL prefix to ./static/ directory on disk
        .nest_service("/static", ServeDir::new("static"))
        // Every unmatched route renders the themed 404 with the requested path
        .fallback(errors::fallback_404)
        // -----------------------------------------------------------------------
        // Middleware layers — applied bottom-up on request, top-down on response
        // -----------------------------------------------------------------------
        // Stamp security headers onto every outgoing response
        .layer(mw::from_fn(add_security_headers))
        // Count requests and per-route hits — inside the limiter so throttled
        // floods (already rejected below) never reach the counters
        .layer(mw::from_fn_with_state(state.clone(), vitals::count))
        // Check rate limit before request reaches any handler
        // Clone limiter into closure so each task gets a shared reference
        .layer(mw::from_fn(move |req, next| {
            let lim = limiter.clone();
            async move { rate_limit(lim, trusted_proxy, req, next).await }
        }))
        // Log every request: method, path, status code, response time
        .layer(TraceLayer::new_for_http())
}

#[cfg(test)]
mod blog_publication_tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    const RETIRED: [&str; 6] = [
        "hosting-machinageist-dev",
        "security-headers-on-machinageist-dev",
        "management-layer-first-network-migration",
        "markdown-is-the-database",
        "two-renderers-one-palette",
        "solarpunk-is-an-operations-question",
    ];

    async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn retired_writing_is_not_public() {
        let app = build(AppState::new());
        for slug in RETIRED {
            assert!(std::path::Path::new(&format!("content/drafts/writing/{slug}.md")).is_file());
            assert_eq!(
                get(&app, &format!("/blog/{slug}")).await.0,
                StatusCode::NOT_FOUND,
                "{slug}"
            );
        }
        for uri in [
            "/",
            "/blog",
            "/search?q=hosting",
            "/search?q=security",
            "/search?q=network",
            "/search?q=markdown",
            "/search?q=palette",
            "/search?q=solarpunk",
        ] {
            let (status, body) = get(&app, uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            for slug in RETIRED {
                assert!(
                    !body.contains(&format!("/blog/{slug}")),
                    "{uri} exposes {slug}"
                );
            }
        }
        let (_, blog) = get(&app, "/blog").await;
        assert!(blog.contains("No writing is published yet."));
        let (_, home) = get(&app, "/").await;
        assert!(!home.contains("Latest writing"));
    }
}

#[cfg(test)]
mod mu_download_tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn archives_and_checksums_are_served_without_changes() {
        let app = build(AppState::new());
        for name in [
            "mu-source-7b08740.tar.gz",
            "mu-7b08740-x86_64-unknown-linux-musl.tar.gz",
            "SHA256SUMS",
        ] {
            let path = format!("static/downloads/mu/7b08740/{name}");
            let expected = std::fs::read(&path).expect("published download exists");
            let response = app
                .clone()
                .oneshot(
                    Request::get(format!("/{path}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            let actual = to_bytes(response.into_body(), expected.len() + 1)
                .await
                .unwrap();
            assert_eq!(actual.as_ref(), expected, "{path}");
        }
    }
}

#[cfg(test)]
mod logic_gate_tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    async fn request(app: &Router, body: Option<&str>) -> (StatusCode, String) {
        let req = match body {
            Some(body) => Request::post("/study/explorers/logic-gates")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(body.to_owned()))
                .unwrap(),
            None => Request::get("/study/explorers/logic-gates")
                .body(Body::empty())
                .unwrap(),
        };
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let html = String::from_utf8(
            to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        (status, html)
    }

    #[tokio::test]
    async fn logic_gate_invalid_submissions_do_not_show_stale_results() {
        let app = build(AppState::new());
        for body in [
            "",
            "gate=AND&a=0",
            "gate=NAND&a=0&b=1",
            "gate=OR&a=2&b=1",
            "gate=XOR&a=1&b=-1",
            "gate=%3Cscript%3E&a=0&b=0",
            "gate=AND&a=000000000000000000000&b=0",
        ] {
            let (status, html) = request(&app, Some(body)).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            assert!(html.contains("Please correct the following:"), "{body}");
            assert!(!html.contains("id=\"logic-result\""), "{body}");
            assert!(!html.contains("truth table</caption>"), "{body}");
            assert!(!html.contains("<script>"), "{body}");
        }
        let (_, corrected) = request(&app, Some("gate=OR&a=1&b=1")).await;
        assert!(corrected.contains("OR: 1 OR 1 = 1"));
    }

    #[tokio::test]
    async fn logic_gate_route_discovery_form_and_security_headers() {
        let app = build(AppState::new());
        let index = app
            .clone()
            .oneshot(Request::get("/study").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(index.status(), StatusCode::OK);
        let html = String::from_utf8(
            to_bytes(index.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(html.contains("href=\"/study/explorers/logic-gates\""));
        let response = app
            .clone()
            .oneshot(
                Request::get("/study/explorers/logic-gates")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let csp = response.headers()["content-security-policy"]
            .to_str()
            .unwrap();
        assert!(csp.contains("script-src 'self'"));
        assert!(csp.contains("style-src 'self'"));
        assert!(csp.contains("form-action 'self'"));
        let html = String::from_utf8(
            to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        let main = html
            .split("<main")
            .nth(1)
            .unwrap()
            .split("</main>")
            .next()
            .unwrap();
        assert!(main.contains("method=\"post\""));
        assert!(main.contains("action=\"/study/explorers/logic-gates\""));
        assert!(!main.contains("<script"));
        assert!(main.contains("<fieldset>") && main.contains("<legend>"));
        for id in ["gate", "a", "b"] {
            assert!(main.contains(&format!("<label for=\"{id}\"")));
        }
        assert!(main.contains("<caption>AND truth table</caption>"));
        assert_eq!(main.matches("scope=\"col\"").count(), 4);
        assert_eq!(main.matches("Current inputs").count(), 1);
        let existing = app
            .oneshot(
                Request::get("/study/drills/subnetting?seed=42")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(existing.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn logic_gate_body_limit_is_route_specific() {
        let app = build(AppState::new());
        let prefix = "gate=AND&a=0&b=0&padding=";
        let at_limit = format!("{prefix}{}", "x".repeat(1024 - prefix.len()));
        assert_eq!(request(&app, Some(&at_limit)).await.0, StatusCode::OK);
        let body = format!("{prefix}{}", "x".repeat(1025 - prefix.len()));
        let (status, _) = request(&app, Some(&body)).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        let response = app
            .oneshot(
                Request::post("/study/drills/subnetting")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_ne!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn logic_gate_default_and_all_truth_table_combinations() {
        let app = build(AppState::new());
        let (status, html) = request(&app, None).await;
        assert_eq!(status, StatusCode::OK);
        assert!(html.contains("AND: 0 AND 0 = 0"));
        for (gate, outputs) in [
            ("AND", [0, 0, 0, 1]),
            ("OR", [0, 1, 1, 1]),
            ("XOR", [0, 1, 1, 0]),
        ] {
            for (i, (a, b)) in [(0, 0), (0, 1), (1, 0), (1, 1)].into_iter().enumerate() {
                let (status, html) = request(&app, Some(&format!("gate={gate}&a={a}&b={b}"))).await;
                assert_eq!(status, StatusCode::OK);
                assert!(
                    html.contains(&format!("{gate}: {a} {gate} {b} = {}", outputs[i])),
                    "{gate} {a} {b}"
                );
                let reason = match (gate, outputs[i]) {
                    ("AND", 0) => "At least one input is 0, so AND outputs 0.",
                    ("AND", 1) => "Both inputs are 1, so AND outputs 1.",
                    ("OR", 0) => "Both inputs are 0, so OR outputs 0.",
                    ("OR", 1) => "At least one input is 1, so OR outputs 1.",
                    ("XOR", 0) => "The inputs are the same, so XOR outputs 0.",
                    ("XOR", 1) => "The inputs differ, so XOR outputs 1.",
                    _ => unreachable!(),
                };
                assert!(html.contains(reason), "{gate} {a} {b}: {reason}");
                for (j, (x, y)) in [(0, 0), (0, 1), (1, 0), (1, 1)].into_iter().enumerate() {
                    let current = if i == j { "Current inputs" } else { "" };
                    assert!(
                        html.contains(&format!(
                            "<tr><td>{x}</td><td>{y}</td><td>{}</td><td>{current}</td></tr>",
                            outputs[j]
                        )),
                        "{gate} row {j}"
                    );
                }
            }
        }
    }
}
