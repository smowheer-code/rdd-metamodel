//! Summarizes what a person still has to decide or confirm.

use std::fs;
use std::io;
use std::path::Path;

use crate::records::{QUESTIONS, STATUS, Section, VERIFICATION, parse_sections, split_criterion};
use crate::{ArtifactKind, collect_artifacts, first_h1, read_text};

/// Returns a Markdown list of unapproved artifacts, open questions, and
/// unverified criteria. Superseded and dropped artifacts are left out.
pub fn overview(root: &Path) -> io::Result<String> {
    let root = fs::canonicalize(root)?;
    let mut artifacts = collect_artifacts(&root, &mut Vec::new())?;
    artifacts.sort_by(|left, right| {
        (left.kind as u8, &left.id, &left.path).cmp(&(right.kind as u8, &right.id, &right.path))
    });

    let mut awaiting = Vec::new();
    let mut questions = Vec::new();
    let mut unverified = Vec::new();
    let mut current = 0;
    for artifact in artifacts {
        let contents = read_text(&artifact.path)?.0;
        let sections = parse_sections(&contents);
        let section = |title: &str| sections.iter().find(|section| section.title == title);
        let id = &artifact.id;
        let title = first_h1(&contents).unwrap_or_else(|| id.clone());

        let status = section(STATUS).map_or("", |section| section.text.trim());
        if status.starts_with("Superseded by ") || status.starts_with("Dropped:") {
            continue;
        }
        current += 1;
        if status == "Proposed" {
            awaiting.push(title.trim().to_owned());
        } else if !status.starts_with("Approved by ") && !status.starts_with("Accepted by ") {
            awaiting.push(format!("{} (no valid status)", title.trim()));
        }

        if let Some(section) = section(QUESTIONS) {
            questions.extend(entries(section).map(|question| format!("{id}: {question}")));
        }
        if artifact.kind != ArtifactKind::Requirement {
            continue;
        }
        for item in section(VERIFICATION)
            .into_iter()
            .flat_map(|section| &section.items)
        {
            if let Some((criterion, record)) = split_criterion(&item.text)
                && let Some(reason) = record.strip_prefix("Unverified:")
            {
                unverified.push(format!("{id} {criterion}: {}", reason.trim()));
            }
        }
    }

    let mut output = format!(
        "# RDD overview\n\n{} of {current} current artifacts await approval.\n",
        awaiting.len()
    );
    for (title, lines) in [
        ("Awaiting approval", awaiting),
        ("Open questions", questions),
        ("Unverified criteria", unverified),
    ] {
        output.push_str(&format!("\n## {title}\n\n"));
        if lines.is_empty() {
            output.push_str("None.\n");
        }
        for line in lines {
            output.push_str(&format!("- {line}\n"));
        }
    }
    Ok(output)
}

/// The questions in a section, whether written as a list or as a paragraph.
fn entries(section: &Section) -> impl Iterator<Item = &str> {
    section
        .items
        .iter()
        .map(|item| item.text.trim())
        .chain([section.text.trim()])
        .filter(|text| {
            let text = text.trim_end_matches('.');
            !text.is_empty() && !text.eq_ignore_ascii_case("none")
        })
}
