// Author:      machinageist
// Date:        2026-08-14
// Description: Handler for /labs — reusable infrastructure planning and
//              verification exercises grouped by subject.
// Notes:       This is a public educational surface, not a deployment tracker.
//              Grouping is derived from the list rather than hardcoded, so a
//              new phase cannot be added to the model and silently fail to
//              render.

use crate::errors::SiteError;
use crate::models::lab::{self, Lab, Phase};
use crate::models::markdown::Heading;
use crate::models::page::Page;
use askama::Template;
use askama_axum::IntoResponse;
use axum::extract::Path as AxumPath;
use std::path::PathBuf;

// Procedures live as Markdown beside the wiki's, so they get the same renderer,
// the same heading anchors, and code blocks that survive a narrow viewport
pub(crate) const LABS_DIR: &str = "content/labs";

// One phase and the labs inside it, in dependency order
pub struct PhaseGroup {
    pub label: &'static str,
    pub blurb: &'static str,
    pub labs: Vec<Lab>,
}

#[derive(Template)]
#[template(path = "labs.html")]
pub struct LabsTemplate {
    pub groups: Vec<PhaseGroup>,
}

impl LabsTemplate {
    pub fn title(&self) -> &str {
        "Labs — machinageist"
    }

    pub fn description(&self) -> &str {
        "Reusable network and service-design exercises with verification and stop conditions."
    }

    pub fn section(&self) -> &str {
        "labs"
    }

    // Count every entry across the phases, for the intro line
    #[cfg(test)]
    pub fn total(&self) -> usize {
        self.groups.iter().map(|group| group.labs.len()).sum()
    }
}

// Describe what each phase is for, so a group heading is not just a label
fn blurb(phase: Phase) -> &'static str {
    match phase {
        Phase::NetworkDesign => {
            "Plan segmentation as a sequence of independently testable changes, beginning with the lowest-risk case."
        }
        Phase::ServiceDesign => {
            "Define each service boundary and prove both intended access and intended denial."
        }
    }
}

// Group the lab list by phase, preserving dependency order within each
fn grouped() -> Vec<PhaseGroup> {
    let labs = lab::all();
    let mut groups: Vec<PhaseGroup> = Vec::new();

    for entry in labs {
        match groups.last_mut() {
            Some(group) if group.label == entry.phase.label() => group.labs.push(entry),
            _ => groups.push(PhaseGroup {
                label: entry.phase.label(),
                blurb: blurb(entry.phase),
                labs: vec![entry],
            }),
        }
    }
    groups
}

// Build the labs view
fn labs_view() -> LabsTemplate {
    LabsTemplate { groups: grouped() }
}

// Render the public lab-reference page
pub async fn labs() -> impl IntoResponse {
    labs_view()
}

// -----------------------------------------------------------------------
// Detail page — /labs/:slug
// -----------------------------------------------------------------------

#[derive(Template)]
#[template(path = "lab_page.html")]
pub struct LabPageTemplate {
    pub lab: Lab,
    // The step-by-step procedure, rendered from content/labs/<slug>.md
    pub page: Page,
    // Derived from the document rather than maintained by hand, so a renamed
    // section cannot leave a contents entry pointing at nothing
    pub outline: Vec<Heading>,
    // The complete reference set, grouped the same way as the index.
    pub groups: Vec<PhaseGroup>,
}

impl LabPageTemplate {
    pub fn title(&self) -> String {
        format!("{} — machinageist", self.lab.name)
    }

    pub fn description(&self) -> &str {
        &self.page.summary
    }

    pub fn section(&self) -> &str {
        "labs"
    }
}

// Build one lab's detail view
//
// The slug is checked against the model rather than passed to the filesystem,
// so an unknown slug is a 404 from the allowlist and never a path read — the
// same shape /learn/:slug uses.
fn lab_page_view(slug: &str) -> Result<LabPageTemplate, SiteError> {
    let lab = lab::all()
        .into_iter()
        .find(|entry| entry.slug == slug)
        .ok_or_else(|| SiteError::PageNotFound(slug.to_string()))?;
    let page = Page::find(&PathBuf::from(LABS_DIR), lab.slug)?;
    let outline = page.outline.clone();
    Ok(LabPageTemplate {
        lab,
        page,
        outline,
        groups: grouped(),
    })
}

// Render one lab's procedure, selected by URL slug
pub async fn lab_page(AxumPath(slug): AxumPath<String>) -> Result<impl IntoResponse, SiteError> {
    lab_page_view(&slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render() -> String {
        labs_view().render().expect("labs template renders")
    }

    #[test]
    fn detail_template_preserves_navigation_and_heading_links() {
        let lab = Lab {
            slug: "segmentation-lab",
            name: "Test exercise",
            why: "Test fixture",
            phase: Phase::NetworkDesign,
        };
        let page = Page::find(&PathBuf::from("content/drafts/labs"), lab.slug)
            .expect("preserved fixture parses");
        let outline = page.outline.clone();
        assert!(!outline.is_empty());
        let view = LabPageTemplate {
            groups: vec![PhaseGroup {
                label: lab.phase.label(),
                blurb: "Test group",
                labs: vec![lab.clone()],
            }],
            lab,
            page,
            outline,
        };
        let html = view.render().expect("detail template renders");
        assert_eq!(html.matches("class=\"active\"").count(), 1);
        let active = html
            .split("<li class=\"active\">")
            .nth(1)
            .and_then(|part| part.split("</li>").next())
            .expect("active entry");
        assert!(active.contains("/labs/segmentation-lab"));
        assert!(html.contains("lab-sidebar"));
        assert!(html.contains("lab-contents"));
        for heading in &view.outline {
            assert!(html.contains(&format!("href=\"#{}\"", heading.id)));
            assert!(html.contains(&format!("id=\"{}\"", heading.id)));
        }
    }

    #[test]
    fn unpublished_labs_are_not_accessible() {
        let slugs = [
            "segmentation-topology",
            "segmentation-prepare",
            "segmentation-lab",
            "segmentation-guest-trusted",
            "segmentation-admin",
            "segmentation-servers",
            "segmentation-mgmt",
            "firewall-policy",
            "bastion-host",
            "remote-access",
            "container-host",
            "media-service",
            "lab-network",
            "rhel-study-box",
        ];
        let html = render();
        for slug in slugs {
            assert!(
                matches!(lab_page_view(slug), Err(SiteError::PageNotFound(_))),
                "{slug}"
            );
            assert!(!html.contains(&format!("/labs/{slug}")));
            assert!(
                PathBuf::from("content/drafts/labs")
                    .join(format!("{slug}.md"))
                    .is_file()
            );
        }
        assert!(html.contains("No labs are published yet"));
    }

    #[test]
    fn an_unknown_lab_slug_is_not_a_path_read() {
        assert!(matches!(
            lab_page_view("../../etc/passwd"),
            Err(SiteError::PageNotFound(_))
        ));
    }

    #[test]
    fn every_lab_in_the_model_reaches_the_page() {
        let rendered = render();
        for entry in lab::all() {
            assert!(
                rendered.contains(entry.name),
                "{} is in the model but not on the page",
                entry.name
            );
        }
    }

    #[test]
    fn grouping_covers_every_phase_without_dropping_entries() {
        let view = labs_view();
        assert_eq!(
            view.total(),
            lab::all().len(),
            "grouping lost or duplicated entries"
        );
        // Phases are contiguous in the model, so each appears exactly once
        let mut labels: Vec<&str> = view.groups.iter().map(|group| group.label).collect();
        let count = labels.len();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), count, "a phase was split across two groups");
    }

    // Same three-place registration the wiki has: a lab needs a model entry and
    // a procedure file, and neither may exist without the other
    #[test]
    fn every_lab_has_a_procedure_and_every_procedure_has_a_lab() {
        let dir = PathBuf::from(LABS_DIR);
        let slugs: Vec<&str> = lab::all().iter().map(|entry| entry.slug).collect();

        for slug in &slugs {
            let path = dir.join(format!("{slug}.md"));
            assert!(
                path.exists(),
                "{} is on the list with no procedure at {}",
                slug,
                path.display()
            );
            Page::find(&dir, slug).unwrap_or_else(|err| panic!("{slug} does not parse: {err:?}"));
        }

        for entry in std::fs::read_dir(&dir).into_iter().flatten() {
            let path = entry.expect("dir entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let stem = path.file_stem().and_then(|s| s.to_str()).expect("utf-8");
            assert!(
                slugs.contains(&stem),
                "orphaned procedure with no lab entry: {}",
                path.display()
            );
        }
    }

    #[test]
    fn no_recovery_work_appears_on_the_page() {
        let rendered = render();
        for stage in ["R0 —", "R1 —", "R2 —", "R3 —", "R4 —"] {
            assert!(
                !rendered.contains(stage),
                "{stage} is recovery work — covered by the blog post, not queued here"
            );
        }
    }

    #[test]
    fn no_certification_is_named_on_the_page() {
        let rendered = render();
        for cert in [
            "Network+",
            "Security+",
            "Server+",
            "CompTIA",
            "RHCSA",
            "CCNA",
        ] {
            assert!(
                !rendered.contains(cert),
                "the labs page names {cert:?} — no cert claim without a booked voucher"
            );
        }
    }
}
