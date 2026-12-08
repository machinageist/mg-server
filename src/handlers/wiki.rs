// Author:      machinageist
// Date:        2026-05-15
// Description: Handlers for the wiki section.
//              `/learn` renders the overview page (content/pages/index.md).
//              `/learn/:slug` renders one tool page (content/pages/<slug>.md).
//              Both responses include a left navigation sidebar with the
//              active entry highlighted.
//              `/wiki` and `/wiki/:slug` are the pre-rename URLs; they permanently
//              redirect to the `/learn` equivalents so old links keep working.
//
// Notes:       A page with `draft: true` in its frontmatter is registered in
//              SIDEBAR like any other, but it is left out of every sidebar
//              and out of search, and a release build answers its URL
//              with a 404. A debug build serves it by direct URL so it can be
//              read while it is being written. Publishing is one frontmatter edit.
//
//              The sidebar groups published pages by subject.

use crate::errors::SiteError;
use crate::models::markdown::Heading;
use crate::models::page::Page;
use askama::Template;
use askama_axum::IntoResponse;
use axum::extract::Path as AxumPath;
use axum::response::{Redirect, Response};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub(crate) const PAGES_DIR: &str = "content/pages";
const OVERVIEW_SLUG: &str = "index";

// Draft pages answer by direct URL in a debug build only. There is no setting
// to leave switched on, so a release build can never serve one
const SERVE_DRAFTS: bool = cfg!(debug_assertions);

// Subject group for a registered page
#[derive(Clone, Copy, PartialEq)]
pub enum Group {
    Overview,
    Networking,
    Linux,
}

// One registered /learn page
pub struct SidebarEntry {
    pub slug: &'static str,
    pub label: &'static str,
    pub group: Group,
}

// Sidebar subject headings
const OVERVIEW_HEADING: &str = "Overview";
const NETWORKING_HEADING: &str = "Networking";
const LINUX_HEADING: &str = "Linux foundations";

// Slugs retired when a page was split or renamed, and the page each now points at.
// Published URLs keep working through a permanent redirect.
const RENAMED_SLUGS: &[(&str, &str)] = &[
    ("network-functions", "vpns-and-ipsec"),
    ("network-applications", "content-delivery-networks"),
];

// Every /learn page on disk is registered here. This is the allowlist of
// servable pages and the one place a page's sidebar label is written. A page
// whose frontmatter says draft: true is registered and not shown
const SIDEBAR: &[SidebarEntry] = &[
    SidebarEntry {
        slug: OVERVIEW_SLUG,
        label: "Education Wiki",
        group: Group::Overview,
    },
    SidebarEntry {
        slug: "osi-model",
        label: "OSI model",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "network-topologies",
        label: "Network topologies",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "traffic-types",
        label: "Network traffic types",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "troubleshooting-method",
        label: "A troubleshooting method",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "transmission-media",
        label: "Transmission media",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "wired-media",
        label: "Wired media",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "wireless-media",
        label: "Wireless media",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "transceivers",
        label: "Transceivers and connectors",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "physical-installations",
        label: "Physical installations",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "ipv4-addressing",
        label: "IPv4 addressing",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "subnetting",
        label: "Subnetting, CIDR, and VLSM",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "ipv6-addressing",
        label: "IPv6 addressing",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "ethernet-and-arp",
        label: "Ethernet frames and ARP",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "switching-technologies",
        label: "Switching technologies",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "spanning-tree",
        label: "Spanning tree: STP and RSTP",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "etherchannel",
        label: "EtherChannel",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "layer-2-security",
        label: "Layer 2 security",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "wireless-technologies",
        label: "Wireless technologies",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "routing-technologies",
        label: "Routing technologies and route selection",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "ospf",
        label: "OSPF, single area",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "first-hop-redundancy",
        label: "First-hop redundancy",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "nat",
        label: "NAT and PAT",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "access-control-lists",
        label: "ACLs and wildcard masks",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "vpns-and-ipsec",
        label: "VPNs and IPsec",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "quality-of-service",
        label: "Quality of service",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "network-protocols",
        label: "Network protocols and ports",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "dhcp-and-dns-services",
        label: "DHCP, DHCP relay, and DNS",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "device-management-protocols",
        label: "NTP, SNMP, syslog, CDP and LLDP",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "securing-device-access",
        label: "Securing device access",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "network-appliances",
        label: "Network appliances",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "content-delivery-networks",
        label: "Content delivery networks",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "request-path-and-tls",
        label: "Request path and TLS",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "cloud-computing",
        label: "Cloud computing concepts",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "software-defined-networking",
        label: "Software-defined networking",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "rest-json-and-config-management",
        label: "REST, JSON, and config management",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "ai-in-network-operations",
        label: "AI in network operations",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "zero-trust-architecture",
        label: "Zero-trust architecture",
        group: Group::Networking,
    },
    SidebarEntry {
        slug: "linux-abstraction-layers",
        label: "Linux abstraction layers",
        group: Group::Linux,
    },
    SidebarEntry {
        slug: "linux-filesystem-hierarchy",
        label: "Filesystem hierarchy",
        group: Group::Linux,
    },
    SidebarEntry {
        slug: "linux-shell",
        label: "The shell and the command line",
        group: Group::Linux,
    },
    SidebarEntry {
        slug: "linux-streams",
        label: "Streams, redirection, and pipes",
        group: Group::Linux,
    },
    SidebarEntry {
        slug: "linux-permissions",
        label: "File permissions and links",
        group: Group::Linux,
    },
    SidebarEntry {
        slug: "linux-archives",
        label: "Archives and compression",
        group: Group::Linux,
    },
];

// One link in the rendered sidebar
pub struct NavEntry {
    pub slug: &'static str,
    pub label: &'static str,
    // The page's main sections, shown when the entry is expanded
    pub anchors: Vec<Heading>,
}

impl NavEntry {
    // The page's URL. The overview lives at the wiki root
    pub fn href(&self) -> String {
        if self.slug == OVERVIEW_SLUG {
            "/learn".to_string()
        } else {
            format!("/learn/{}", self.slug)
        }
    }
}

// Heading level a sidebar entry lists when expanded. Subsections are left to
// the page itself
const ANCHOR_LEVEL: u8 = 2;

// Collect the main sections of every published page, keyed by slug
fn page_anchors(drafts: &[&str]) -> HashMap<&'static str, Vec<Heading>> {
    SIDEBAR
        .iter()
        .filter(|entry| !drafts.contains(&entry.slug))
        .map(|entry| {
            let anchors = Page::outline_of(Path::new(PAGES_DIR), entry.slug)
                .into_iter()
                .filter(|heading| heading.level == ANCHOR_LEVEL)
                .collect();
            (entry.slug, anchors)
        })
        .collect()
}

// One heading's worth of links in a rendered sidebar ordering
pub struct NavSection {
    pub heading: &'static str,
    pub entries: Vec<NavEntry>,
}

impl NavSection {
    // Decide whether the group renders expanded: when it holds the page being
    // read. The overview group is always open, since it is one link
    pub fn starts_open(&self, active: &str) -> bool {
        self.heading == OVERVIEW_HEADING || self.entries.iter().any(|entry| entry.slug == active)
    }
}

#[derive(Template)]
#[template(path = "wiki_page.html")]
pub struct WikiPageTemplate {
    pub page: Page,
    pub sections: Vec<NavSection>,
    pub active_slug: &'static str,
}

impl WikiPageTemplate {
    pub fn title(&self) -> &str {
        &self.page.title
    }

    pub fn description(&self) -> &str {
        &self.page.summary
    }

    pub fn section(&self) -> &str {
        "wiki"
    }
}

// Render the wiki overview page
pub async fn index() -> Result<impl IntoResponse, SiteError> {
    render_for_slug(OVERVIEW_SLUG).await
}

// Render one education-wiki page selected by URL slug, or redirect a retired one
pub async fn page(AxumPath(slug): AxumPath<String>) -> Result<Response, SiteError> {
    if let Some(allowed) = lookup_sidebar_slug(&slug)
        && is_servable(allowed, SERVE_DRAFTS)
    {
        return Ok(render_for_slug(allowed).await?.into_response());
    }
    if let Some(target) = renamed_slug(&slug) {
        return Ok(Redirect::permanent(&format!("/learn/{target}")).into_response());
    }
    Err(SiteError::PageNotFound(slug))
}

// Load a page from disk and wrap it with the sidebar context
async fn render_for_slug(slug: &'static str) -> Result<WikiPageTemplate, SiteError> {
    let pages_dir = PathBuf::from(PAGES_DIR);
    let page = Page::find(&pages_dir, slug)?;
    Ok(WikiPageTemplate {
        page,
        sections: nav_sections(&draft_slugs()),
        active_slug: slug,
    })
}

// Build a single subject-based navigation, excluding drafts.
fn nav_sections(drafts: &[&str]) -> Vec<NavSection> {
    let anchors = page_anchors(drafts);
    [
        (Group::Overview, OVERVIEW_HEADING),
        (Group::Networking, NETWORKING_HEADING),
        (Group::Linux, LINUX_HEADING),
    ]
    .into_iter()
    .filter_map(|(group, heading)| {
        let mut entries: Vec<NavEntry> = SIDEBAR
            .iter()
            .filter(|entry| entry.group == group && !drafts.contains(&entry.slug))
            .map(|entry| NavEntry {
                slug: entry.slug,
                label: entry.label,
                anchors: anchors.get(entry.slug).cloned().unwrap_or_default(),
            })
            .collect();
        entries.sort_by_key(|entry| entry.label.to_ascii_lowercase());
        if entries.is_empty() {
            None
        } else {
            Some(NavSection { heading, entries })
        }
    })
    .collect()
}

// Permanently redirect the legacy /wiki root to /learn
pub async fn redirect_index() -> Redirect {
    Redirect::permanent("/learn")
}

// Permanently redirect a legacy /wiki/:slug URL to its /learn/:slug equivalent
pub async fn redirect_page(AxumPath(slug): AxumPath<String>) -> Result<Redirect, SiteError> {
    if !crate::models::slug::is_safe(&slug) {
        return Err(SiteError::PageNotFound(slug));
    }
    Ok(Redirect::permanent(&format!("/learn/{slug}")))
}

// List every slug registered in the sidebar, drafts included
pub(crate) fn sidebar_slugs() -> Vec<&'static str> {
    SIDEBAR.iter().map(|entry| entry.slug).collect()
}

// List the registered slugs whose page is still a draft
fn draft_slugs() -> Vec<&'static str> {
    sidebar_slugs()
        .into_iter()
        .filter(|slug| Page::is_draft(Path::new(PAGES_DIR), slug))
        .collect()
}

// List the slugs a reader can reach: the allowlist for search and for links
pub(crate) fn published_slugs() -> Vec<&'static str> {
    let drafts = draft_slugs();
    sidebar_slugs()
        .into_iter()
        .filter(|slug| !drafts.contains(slug))
        .collect()
}

// Decide whether a registered page may be served. A draft is served only
// when the build allows it
fn is_servable(slug: &str, serve_drafts: bool) -> bool {
    serve_drafts || !Page::is_draft(Path::new(PAGES_DIR), slug)
}

// Look up where a retired slug now lives
fn renamed_slug(slug: &str) -> Option<&'static str> {
    RENAMED_SLUGS
        .iter()
        .find(|(old, _)| *old == slug)
        .map(|(_, new)| *new)
}

// Look up a slug in the sidebar; returns the static slug reference if known
fn lookup_sidebar_slug(slug: &str) -> Option<&'static str> {
    SIDEBAR
        .iter()
        .find(|entry| entry.slug == slug)
        .map(|entry| entry.slug)
}

#[cfg(test)]
mod tests {
    use super::*;
    use askama::Template;

    #[test]
    fn rendering_overview_template_includes_sidebar_and_content() {
        let page =
            Page::find(&PathBuf::from(PAGES_DIR), OVERVIEW_SLUG).expect("overview page must exist");
        let html = WikiPageTemplate {
            page,
            sections: nav_sections(&[]),
            active_slug: OVERVIEW_SLUG,
        }
        .render()
        .expect("template renders");
        assert!(html.contains("wiki-layout"), "missing wiki layout shell");
        assert!(html.contains("wiki-sidebar"), "missing sidebar block");
        assert!(
            html.contains("/learn/network-appliances"),
            "sidebar should link to the networking education pages"
        );
        assert!(
            html.contains("class=\"active\""),
            "active class should appear on the overview entry"
        );
        assert!(
            html.contains("Education wiki"),
            "overview should frame the wiki as a public education resource"
        );
        assert!(
            html.contains("Understand → Practice → Evidence"),
            "overview should explain the education cluster model"
        );
    }

    #[test]
    fn rendering_education_page_marks_correct_active_entry() {
        let slug = "osi-model";
        let page = Page::find(&PathBuf::from(PAGES_DIR), slug).expect("OSI page must exist");
        let html = WikiPageTemplate {
            page,
            sections: nav_sections(&[]),
            active_slug: slug,
        }
        .render()
        .expect("template renders");
        assert_eq!(html.matches("class=\"active\"").count(), 1);
        let active = html
            .split("<li class=\"active\">")
            .nth(1)
            .expect("active entry");
        assert!(
            active
                .split("</li>")
                .next()
                .unwrap()
                .contains("/learn/osi-model")
        );
        assert!(!html.contains("data-view="));
        assert!(!html.contains("learn-order.js"));
    }

    // End-to-end guard for the heading-anchor pass in models::markdown: a real
    // published page, rendered through the real template, must come out with
    // addressable section ids. Unit tests cover the slug rules; this covers the
    // wiring actually reaching the page a reader sees.
    #[test]
    fn published_pages_render_addressable_section_anchors() {
        let slug = "osi-model";
        let page = Page::find(&PathBuf::from(PAGES_DIR), slug).expect("OSI page must exist");
        let html = WikiPageTemplate {
            page,
            sections: nav_sections(&[]),
            active_slug: slug,
        }
        .render()
        .expect("template renders");

        assert!(
            html.contains(r#"<h2 id="overview""#),
            "article headings should carry generated ids"
        );
        assert!(
            html.contains(r##"class="heading-anchor" href="#overview""##),
            "each heading should trail a permalink to its own id"
        );
        assert!(
            html.contains(r#"id="encapsulation-and-decapsulation""#),
            "multi-word headings should slug predictably, so cross-page links stay stable"
        );
    }

    // Each sidebar entry expands to the page's own sections. Only the page
    // being read starts expanded, and the links are plain anchors, so it all
    // works with JavaScript off
    #[test]
    fn sidebar_entries_expand_to_the_page_sections() {
        let slug = "osi-model";
        let page = Page::find(&PathBuf::from(PAGES_DIR), slug).expect("OSI page must exist");
        let sections = nav_sections(&[]);
        let html = WikiPageTemplate {
            page,
            sections,
            active_slug: slug,
        }
        .render()
        .expect("template renders");

        assert!(html.contains("href=\"/learn/osi-model#encapsulation-and-decapsulation\""));
        assert!(html.contains("href=\"/learn/subnetting#subnet-masks\""));
        assert!(
            html.contains("href=\"/learn#"),
            "the overview links from the wiki root"
        );
        // Only the active entry starts open
        assert_eq!(
            html.matches("<details class=\"wiki-entry\" open>").count(),
            1
        );
        assert!(html.matches("<details class=\"wiki-entry\">").count() > 15);
        // The group holding this page is open, and a group that does not
        // hold it is collapsed
        let open_group = html
            .split("<details class=\"wiki-section\" open>")
            .find(|group| {
                group
                    .trim_start()
                    .starts_with("<summary><h2>Networking</h2>")
            })
            .expect("the group holding the page is open");
        assert!(open_group.contains("<li class=\"active\">"));
        assert!(html.contains("<details class=\"wiki-section\">"));
        // Subsections are left to the page
        assert!(!html.contains("href=\"/learn/subnetting#ccna-200-301\""));
    }

    // A retired slug must redirect somewhere real, and must not also be served
    #[test]
    fn renamed_slugs_point_at_published_pages() {
        for (old, new) in RENAMED_SLUGS {
            assert!(
                lookup_sidebar_slug(old).is_none(),
                "{old} is retired but still in the sidebar"
            );
            assert!(
                lookup_sidebar_slug(new).is_some(),
                "{old} redirects to {new}, which is not a published page"
            );
        }
    }

    #[test]
    fn subject_sidebar_lists_every_published_page_once() {
        let sections = nav_sections(&draft_slugs());
        assert_eq!(
            sections.iter().map(|s| s.heading).collect::<Vec<_>>(),
            [OVERVIEW_HEADING, NETWORKING_HEADING, LINUX_HEADING]
        );
        let mut listed: Vec<_> = sections
            .iter()
            .flat_map(|s| s.entries.iter().map(|e| e.slug))
            .collect();
        let mut published = published_slugs();
        listed.sort_unstable();
        published.sort_unstable();
        assert_eq!(listed, published);
        assert!(sections[1].entries.iter().any(|e| e.slug == "osi-model"));
        assert!(sections[2].entries.iter().any(|e| e.slug == "linux-shell"));
    }

    #[test]
    fn draft_pages_and_empty_groups_are_excluded() {
        let drafts: Vec<_> = SIDEBAR
            .iter()
            .filter(|e| e.group == Group::Linux)
            .map(|e| e.slug)
            .collect();
        let sections = nav_sections(&drafts);
        assert!(!sections.iter().any(|s| s.heading == LINUX_HEADING));
        assert!(
            sections
                .iter()
                .flat_map(|s| &s.entries)
                .all(|e| !drafts.contains(&e.slug))
        );
    }

    // The gate itself, against a real draft on disk. A release build passes
    // false, a debug build passes true
    #[test]
    fn a_draft_page_is_served_only_when_the_build_allows_it() {
        let draft = *draft_slugs()
            .first()
            .expect("at least one page is a draft while the CCNA pages are being written");
        assert!(!is_servable(draft, false), "{draft} must 404 in release");
        assert!(is_servable(draft, true), "{draft} should load in debug");
        assert!(
            is_servable("osi-model", false),
            "published pages always load"
        );
    }

    // Drafts are registered but never offered, and the published list is the
    // rest of the sidebar
    #[test]
    fn published_slugs_are_the_sidebar_minus_drafts() {
        let drafts = draft_slugs();
        let published = published_slugs();
        assert_eq!(published.len() + drafts.len(), sidebar_slugs().len());
        for slug in &drafts {
            assert!(
                !published.contains(slug),
                "{slug} is a draft and is offered"
            );
        }
        for entry in nav_sections(&drafts).iter().flat_map(|s| &s.entries) {
            assert!(
                published.contains(&entry.slug),
                "{} is not published",
                entry.slug
            );
        }
    }

    #[test]
    fn unknown_slug_returns_none() {
        assert!(lookup_sidebar_slug("does-not-exist").is_none());
    }

    // B5 gap G4. SIDEBAR and tests/wiki_pages.rs::WIKI_SLUGS are deliberately
    // separate so the test crate stays decoupled from the bin, but until now each
    // was only checked against disk — so the two copies could disagree with each
    // other silently as long as both happened to name real files. This is the
    // guard that makes the duplication honest (criteria 5A/5B).
    #[test]
    fn sidebar_and_the_test_crate_agree_on_the_page_list() {
        let source = std::fs::read_to_string("tests/wiki_pages.rs")
            .expect("the integration test file must exist");
        let list = source
            .split_once("const WIKI_SLUGS: &[&str] = &[")
            .and_then(|(_, rest)| rest.split_once("];"))
            .map(|(body, _)| body)
            .expect("WIKI_SLUGS must still be declared as a slice literal");

        let mut declared: Vec<String> = list
            .split(',')
            .map(|entry| entry.trim().trim_matches('"').to_string())
            .filter(|entry| !entry.is_empty())
            .collect();
        let mut offered: Vec<String> = sidebar_slugs().iter().map(|s| s.to_string()).collect();
        declared.sort();
        offered.sort();

        assert_eq!(
            offered, declared,
            "SIDEBAR and WIKI_SLUGS have drifted apart — every published page must appear \
             in both"
        );
    }

    // Cross-page links now address sections, so a renamed heading silently breaks
    // a link that still resolves to a real page. Checked here rather than in the
    // test crate because only this side can call the real renderer, and a second
    // copy of the slug rules would be the drift it is meant to prevent.
    #[test]
    fn every_section_anchor_in_the_corpus_resolves() {
        let pages_dir = PathBuf::from(PAGES_DIR);
        let mut ids: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();

        for slug in sidebar_slugs() {
            let html = Page::find(&pages_dir, slug)
                .unwrap_or_else(|err| panic!("load {slug}: {err:?}"))
                .content_html;
            let found = html
                .match_indices(" id=\"")
                .map(|(index, marker)| {
                    html[index + marker.len()..]
                        .split('"')
                        .next()
                        .unwrap_or_default()
                        .to_string()
                })
                .collect();
            ids.insert(slug.to_string(), found);
        }

        let mut checked = 0;
        for slug in sidebar_slugs() {
            let raw = std::fs::read_to_string(pages_dir.join(format!("{slug}.md")))
                .unwrap_or_else(|err| panic!("read {slug}: {err}"));
            for (index, _) in raw.match_indices("/learn/") {
                let tail: String = raw[index + "/learn/".len()..]
                    .chars()
                    .take_while(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-' || *c == '#'
                    })
                    .collect();
                let Some((target, fragment)) = tail.split_once('#') else {
                    continue;
                };
                let known = ids
                    .get(target)
                    .unwrap_or_else(|| panic!("{slug}.md links to unknown page {target}"));
                assert!(
                    known.iter().any(|id| id == fragment),
                    "{slug}.md links to /learn/{target}#{fragment}, but that page has no such \
                     heading id. Available: {known:?}"
                );
                checked += 1;
            }
        }
        assert!(
            checked > 0,
            "anchor checker matched nothing — it has broken"
        );
    }

    #[tokio::test]
    async fn legacy_wiki_root_redirects_to_learn() {
        let response = redirect_index().await.into_response();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::PERMANENT_REDIRECT
        );
        assert_eq!(response.headers().get("location").unwrap(), "/learn");
    }

    #[tokio::test]
    async fn legacy_wiki_slug_redirects_to_matching_learn_slug() {
        let response = redirect_page(AxumPath("osi-model".to_string()))
            .await
            .into_response();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::PERMANENT_REDIRECT
        );
        assert_eq!(
            response.headers().get("location").unwrap(),
            "/learn/osi-model"
        );
    }

    #[tokio::test]
    async fn legacy_wiki_rejects_invalid_slugs() {
        let response = redirect_page(AxumPath("two words".to_owned()))
            .await
            .into_response();
        assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
        assert!(!response.headers().contains_key("location"));
    }
}
