// Author:      machinageist
// Date:        2026-08-21
// Description: Public metadata for reusable lab exercises. The entries describe
//              educational patterns, not the state or topology of a live network.

#[derive(Debug, Clone)]
pub struct Lab {
    pub slug: &'static str,
    pub name: &'static str,
    pub why: &'static str,
    pub phase: Phase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Phase {
    NetworkDesign,
    ServiceDesign,
}

impl Phase {
    pub fn label(&self) -> &'static str {
        match self {
            Phase::NetworkDesign => "Network design",
            Phase::ServiceDesign => "Service design",
        }
    }
}

impl std::fmt::Display for Phase {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.label())
    }
}

pub fn all() -> Vec<Lab> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashSet, path::Path};

    #[test]
    fn public_lab_metadata_is_complete_and_unique() {
        let labs = all();
        let mut slugs = HashSet::new();

        for lab in labs {
            assert!(slugs.insert(lab.slug), "duplicate lab slug: {}", lab.slug);
            assert!(!lab.name.is_empty());
            assert!(!lab.why.is_empty());
            assert!(
                Path::new("content/labs")
                    .join(format!("{}.md", lab.slug))
                    .is_file(),
                "{} has no matching educational page",
                lab.slug
            );
        }
    }

    #[test]
    fn public_metadata_does_not_describe_live_operations() {
        let copy = all()
            .iter()
            .map(|lab| format!("{} {}", lab.name, lab.why))
            .collect::<Vec<_>>()
            .join("\n");

        for disclosure in [
            "VLAN 10",
            "VLAN 20",
            "VLAN 30",
            "VLAN 40",
            "VLAN 50",
            "VLAN 60",
            "Tailscale",
            "WireGuard",
            "Proxmox",
            "Corosync",
            "runbooks/",
            "recovery exit gate",
            "the VM exists",
            "does not exist yet",
        ] {
            assert!(
                !copy.contains(disclosure),
                "public lab metadata contains operational detail: {disclosure}"
            );
        }
    }
}
