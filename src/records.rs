//! Checks the sections that `.rdd/MODEL.md` requires inside each artifact.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

use crate::{Artifact, ArtifactKind, Diagnostic, MarkdownLink, read_text};

pub(crate) const STATUS: &str = "Status";
const CRITERIA: &str = "Acceptance criteria";
pub(crate) const QUESTIONS: &str = "Open questions";
pub(crate) const VERIFICATION: &str = "Verification";

/// A second-level section. Code blocks and HTML comments are left out of its text.
pub(crate) struct Section {
    pub(crate) title: String,
    line: usize,
    range: Range<usize>,
    pub(crate) text: String,
    pub(crate) items: Vec<Item>,
}

/// A top-level list item, including any nested content.
#[derive(Default)]
pub(crate) struct Item {
    line: usize,
    range: Range<usize>,
    pub(crate) text: String,
    code: Vec<String>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Status {
    Proposed,
    Approved,
    Retired,
}

pub(crate) fn validate_records(
    root: &Path,
    artifacts: &[Artifact],
    links_by_file: &HashMap<PathBuf, Vec<MarkdownLink>>,
    diagnostics: &mut Vec<Diagnostic>,
) -> io::Result<()> {
    let kinds: HashMap<&Path, ArtifactKind> = artifacts
        .iter()
        .map(|artifact| (artifact.path.as_path(), artifact.kind))
        .collect();

    for artifact in artifacts {
        let contents = read_text(&artifact.path)?.0;
        let sections = parse_sections(&contents);
        let mut checker = Checker {
            root,
            artifact,
            sections: &sections,
            links: links_by_file
                .get(&artifact.path)
                .map_or(&[], |links| links.as_slice()),
            kinds: &kinds,
            diagnostics,
        };
        let status = checker.status();
        checker.open_questions(status);
        if artifact.kind == ArtifactKind::Adr {
            checker.adr_relationship();
        }
        if artifact.kind == ArtifactKind::Requirement && status != Some(Status::Retired) {
            let criteria = checker.acceptance_criteria();
            checker.verification(&criteria)?;
        }
    }
    Ok(())
}

struct Checker<'a> {
    root: &'a Path,
    artifact: &'a Artifact,
    sections: &'a [Section],
    links: &'a [MarkdownLink],
    kinds: &'a HashMap<&'a Path, ArtifactKind>,
    diagnostics: &'a mut Vec<Diagnostic>,
}

impl<'a> Checker<'a> {
    fn report(&mut self, line: Option<usize>, message: impl Into<String>) {
        self.diagnostics
            .push(Diagnostic::new(&self.artifact.path, line, message));
    }

    /// Finds a section and reports duplicates, which would make it ambiguous.
    fn section(&mut self, title: &str) -> Option<&'a Section> {
        let mut matching = self
            .sections
            .iter()
            .filter(|section| section.title == title);
        let first = matching.next()?;
        if let Some(duplicate) = matching.next() {
            self.report(
                Some(duplicate.line),
                format!("artifact must contain only one `## {title}` section"),
            );
        }
        Some(first)
    }

    fn required_section(&mut self, title: &str) -> Option<&'a Section> {
        let section = self.section(title);
        if section.is_none() {
            let id = &self.artifact.id;
            self.report(None, format!("{id} must contain a `## {title}` section"));
        }
        section
    }

    fn links_in(&self, range: &Range<usize>) -> impl Iterator<Item = &'a MarkdownLink> + use<'a> {
        let range = range.clone();
        self.links
            .iter()
            .filter(move |link| range.contains(&link.offset))
    }

    fn status(&mut self) -> Option<Status> {
        let section = self.required_section(STATUS)?;
        let approval = if self.artifact.kind == ArtifactKind::Adr {
            "Accepted"
        } else {
            "Approved"
        };
        let text = section.text.trim();
        if section.items.is_empty() {
            if text == "Proposed" {
                return Some(Status::Proposed);
            }
            if let Some(reason) = text.strip_prefix("Dropped:")
                && !reason.trim().is_empty()
            {
                return Some(Status::Retired);
            }
            if text.starts_with("Superseded by ") {
                let replaced = self.links_in(&section.range).any(|link| {
                    link.target.as_ref().is_some_and(|target| {
                        *target != self.artifact.path
                            && self.kinds.get(target.as_path()) == Some(&self.artifact.kind)
                    })
                });
                if !replaced {
                    self.report(
                        Some(section.line),
                        "`Superseded by` must link to another artifact of the same type",
                    );
                }
                return Some(Status::Retired);
            }
            if let Some((name, date)) = text
                .strip_prefix(approval)
                .and_then(|rest| rest.strip_prefix(" by "))
                .and_then(|rest| rest.rsplit_once(" on "))
                && !name.trim().is_empty()
                && is_date(date)
            {
                return Some(Status::Approved);
            }
        }
        self.report(
            Some(section.line),
            format!(
                "status must be `Proposed`, `{approval} by <name> on <YYYY-MM-DD>`, `Superseded by <link>`, or `Dropped: <reason>`"
            ),
        );
        None
    }

    fn open_questions(&mut self, status: Option<Status>) {
        let Some(section) = self.section(QUESTIONS) else {
            return;
        };
        let text = section.text.trim().trim_end_matches('.');
        let is_open = !(text.is_empty() || text.eq_ignore_ascii_case("none"))
            || section
                .items
                .iter()
                .any(|item| !item.text.trim().is_empty());
        if is_open && status == Some(Status::Approved) {
            self.report(
                Some(section.line),
                "an approved artifact must not have open questions",
            );
        }
    }

    fn adr_relationship(&mut self) {
        let is_linked = self.links.iter().any(|link| {
            link.target.as_ref().is_some_and(|target| {
                matches!(
                    self.kinds.get(target.as_path()),
                    Some(ArtifactKind::Goal | ArtifactKind::Requirement)
                )
            })
        });
        if !is_linked {
            let id = &self.artifact.id;
            self.report(
                None,
                format!("{id} must link to at least one goal or requirement"),
            );
        }
    }

    fn acceptance_criteria(&mut self) -> Vec<(String, usize)> {
        let Some(section) = self.required_section(CRITERIA) else {
            return Vec::new();
        };
        let mut criteria: Vec<(String, usize)> = Vec::new();
        for item in &section.items {
            let Some((id, text)) = split_criterion(&item.text) else {
                self.report(
                    Some(item.line),
                    "acceptance criterion must start with an ID such as `AC-1:`",
                );
                continue;
            };
            if text.is_empty() {
                self.report(
                    Some(item.line),
                    format!("{id} must state an observable result"),
                );
            }
            if criteria.iter().any(|(existing, _)| existing == id) {
                self.report(
                    Some(item.line),
                    format!("duplicate acceptance criterion {id}"),
                );
            } else {
                criteria.push((id.to_owned(), item.line));
            }
        }
        if section.items.is_empty() {
            self.report(
                Some(section.line),
                "acceptance criteria must list at least one `- AC-1: ...` item",
            );
        }
        criteria
    }

    fn verification(&mut self, criteria: &[(String, usize)]) -> io::Result<()> {
        let Some(section) = self.required_section(VERIFICATION) else {
            return Ok(());
        };

        let goal_offsets: Vec<_> = self
            .links
            .iter()
            .filter(|link| {
                link.target.as_ref().is_some_and(|target| {
                    self.kinds.get(target.as_path()) == Some(&ArtifactKind::Goal)
                })
            })
            .map(|link| link.offset)
            .collect();
        if !goal_offsets.is_empty()
            && goal_offsets
                .iter()
                .all(|offset| *offset >= section.range.start)
        {
            self.report(
                Some(section.line),
                "requirement must link to a goal before its `## Verification` section",
            );
        }

        let mut with_evidence = HashSet::new();
        let mut unverified = HashSet::new();
        for item in &section.items {
            let Some((id, record)) = split_criterion(&item.text) else {
                self.report(
                    Some(item.line),
                    "verification record must start with a criterion ID such as `AC-1:`",
                );
                continue;
            };
            if !criteria.iter().any(|(existing, _)| existing == id) {
                self.report(
                    Some(item.line),
                    format!("verification record refers to unknown criterion {id}"),
                );
            }
            if let Some(reason) = record.strip_prefix("Unverified:") {
                if reason.trim().is_empty() {
                    self.report(
                        Some(item.line),
                        "`Unverified:` must be followed by a non-empty rationale",
                    );
                }
                unverified.insert(id);
            } else {
                self.evidence(item, record)?;
                with_evidence.insert(id);
            }
        }

        for (id, line) in criteria {
            let has_evidence = with_evidence.contains(id.as_str());
            let is_unverified = unverified.contains(id.as_str());
            if !has_evidence && !is_unverified {
                self.report(
                    Some(*line),
                    format!("{id} needs a record under `## Verification`"),
                );
            } else if has_evidence && is_unverified {
                self.report(
                    Some(section.line),
                    format!(
                        "{id} is recorded as both verified and unverified; split the criterion or remove one record"
                    ),
                );
            }
        }
        Ok(())
    }

    fn evidence(&mut self, item: &Item, record: &str) -> io::Result<()> {
        let is_test = record.starts_with("Test ");
        if !is_test && !record.starts_with("Review ") {
            self.report(
                Some(item.line),
                "verification record must be `Test`, `Review`, or `Unverified:`",
            );
            return Ok(());
        }

        let links: Vec<_> = self.links_in(&item.range).collect();
        if !links.iter().any(|link| link.relative) {
            self.report(
                Some(item.line),
                "evidence needs a relative link to the file that contains it",
            );
        }
        let mut files = Vec::new();
        for link in links {
            // An unresolved target already has its own diagnostic.
            let Some(target) = link.target.as_ref().filter(|_| link.relative) else {
                continue;
            };
            let in_artifacts = ["goals", "requirements", "adrs"]
                .iter()
                .any(|directory| target.starts_with(self.root.join(".rdd").join(directory)));
            if in_artifacts {
                self.report(
                    Some(link.line),
                    "an RDD artifact cannot be evidence for a requirement",
                );
            } else if !target.is_file() || fs::metadata(target)?.len() == 0 {
                self.report(Some(link.line), "evidence must be a non-empty file");
            } else {
                files.push(target);
            }
        }

        if is_test {
            let Some(name) = item.code.first().filter(|name| !name.trim().is_empty()) else {
                self.report(
                    Some(item.line),
                    "test evidence must name the test in backticks",
                );
                return Ok(());
            };
            if !files.is_empty() {
                let mut found = false;
                for file in files {
                    found |= String::from_utf8_lossy(&fs::read(file)?).contains(name.as_str());
                }
                if !found {
                    self.report(
                        Some(item.line),
                        format!("test `{name}` does not appear in the linked file"),
                    );
                }
            }
        } else {
            let has_date = record
                .split(" on ")
                .skip(1)
                .any(|rest| rest.split_whitespace().next().is_some_and(is_date));
            if !has_date || item.code.is_empty() {
                self.report(
                    Some(item.line),
                    "review evidence must end with `on <YYYY-MM-DD>` and the reviewed revision in backticks",
                );
            }
        }
        Ok(())
    }
}

pub(crate) fn parse_sections(contents: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut heading: Option<(usize, String)> = None;
    let mut in_section = false;
    let mut item_depth = 0usize;
    let mut skipped_depth = 0usize;

    for (event, range) in Parser::new(contents).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) if level <= HeadingLevel::H2 => {
                if in_section && let Some(section) = sections.last_mut() {
                    section.range.end = range.start;
                }
                in_section = false;
                if level == HeadingLevel::H2 {
                    heading = Some((range.start, String::new()));
                } else {
                    skipped_depth += 1;
                }
            }
            Event::End(TagEnd::Heading(HeadingLevel::H1)) => {
                skipped_depth = skipped_depth.saturating_sub(1);
            }
            Event::End(TagEnd::Heading(HeadingLevel::H2)) => {
                if let Some((start, title)) = heading.take() {
                    sections.push(Section {
                        title: title.trim().to_owned(),
                        line: line_number(contents, start),
                        range: range.end..contents.len(),
                        text: String::new(),
                        items: Vec::new(),
                    });
                    in_section = true;
                }
            }
            Event::Start(Tag::CodeBlock(_)) => skipped_depth += 1,
            Event::End(TagEnd::CodeBlock) => skipped_depth = skipped_depth.saturating_sub(1),
            Event::Start(Tag::Item) => {
                item_depth += 1;
                if item_depth == 1
                    && in_section
                    && let Some(section) = sections.last_mut()
                {
                    section.items.push(Item {
                        line: line_number(contents, range.start),
                        range,
                        ..Item::default()
                    });
                }
            }
            Event::End(TagEnd::Item) => item_depth = item_depth.saturating_sub(1),
            Event::Text(_)
            | Event::Code(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::End(TagEnd::Paragraph) => {
                let text = match &event {
                    Event::Text(text) | Event::Code(text) => text.as_ref(),
                    _ => " ",
                };
                if skipped_depth > 0 {
                    continue;
                }
                if let Some((_, title)) = &mut heading {
                    title.push_str(text);
                } else if in_section && let Some(section) = sections.last_mut() {
                    if item_depth == 0 {
                        section.text.push_str(text);
                    } else if let Some(item) = section.items.last_mut() {
                        item.text.push_str(text);
                        if matches!(event, Event::Code(_)) {
                            item.code.push(text.to_owned());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    sections
}

fn line_number(contents: &str, offset: usize) -> usize {
    contents[..offset]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1
}

/// Splits `AC-1: text` into its ID and trimmed text.
pub(crate) fn split_criterion(text: &str) -> Option<(&str, &str)> {
    let (id, rest) = text.trim().split_once(':')?;
    let number = id.strip_prefix("AC-")?;
    let is_valid = !number.is_empty()
        && !number.starts_with('0')
        && number.bytes().all(|byte| byte.is_ascii_digit());
    is_valid.then(|| (id, rest.trim()))
}

fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: Range<usize>| -> Option<u32> {
        let digits = text.get(range)?;
        digits
            .bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| digits.parse().ok())?
    };
    number(0..4).is_some()
        && number(5..7).is_some_and(|month| (1..=12).contains(&month))
        && number(8..10).is_some_and(|day| (1..=31).contains(&day))
}
