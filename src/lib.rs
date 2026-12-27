// RDD: REQ-0007

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

const IGNORED_DIRECTORIES: &[&str] = &[".git", "build", "dist", "node_modules", "target", "vendor"];
const TRACE_MARKER_PREFIX: &str = concat!("RDD", ":");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ArtifactKind {
    Goal,
    Requirement,
    Adr,
}

impl ArtifactKind {
    fn directory(self) -> &'static str {
        match self {
            Self::Goal => "goals",
            Self::Requirement => "requirements",
            Self::Adr => "adrs",
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            Self::Goal => "G",
            Self::Requirement => "REQ",
            Self::Adr => "ADR",
        }
    }
}

#[derive(Clone, Debug)]
struct Artifact {
    id: String,
    kind: ArtifactKind,
    path: PathBuf,
}

#[derive(Clone, Debug)]
struct MarkdownLink {
    destination: String,
    offset: usize,
    relative: bool,
    target: Option<PathBuf>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub path: PathBuf,
    pub line: Option<usize>,
    pub message: String,
}

impl Diagnostic {
    fn new(path: impl Into<PathBuf>, line: Option<usize>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            line,
            message: message.into(),
        }
    }

    pub fn display(&self, root: &Path) -> String {
        let path = self.path.strip_prefix(root).unwrap_or(&self.path).display();
        match self.line {
            Some(line) => format!("{path}:{line}: error: {}", self.message),
            None => format!("{path}: error: {}", self.message),
        }
    }
}

/// Validates RDD artifacts and their declared local trace links under `root`.
pub fn validate(root: &Path) -> io::Result<Vec<Diagnostic>> {
    let root = fs::canonicalize(root)?;
    if !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("project root is not a directory: {}", root.display()),
        ));
    }

    let mut diagnostics = Vec::new();
    let artifacts = collect_artifacts(&root, &mut diagnostics)?;
    let artifacts_by_path: HashMap<_, _> = artifacts
        .iter()
        .map(|artifact| (artifact.path.clone(), artifact.kind))
        .collect();
    let requirement_ids: HashSet<_> = artifacts
        .iter()
        .filter(|artifact| artifact.kind == ArtifactKind::Requirement)
        .map(|artifact| artifact.id.as_str())
        .collect();

    let markdown_paths = collect_files(&root, is_markdown_file, false)?;
    let mut links_by_file = HashMap::new();
    for path in markdown_paths {
        let contents = fs::read_to_string(&path)?;
        let links = parse_markdown_links(&contents);
        let resolved_links = links
            .into_iter()
            .map(|(destination, line, offset)| {
                resolve_link(&root, &path, destination, line, offset, &mut diagnostics)
            })
            .collect::<io::Result<Vec<_>>>()?;
        links_by_file.insert(path, resolved_links);
    }

    validate_required_relationships(
        &artifacts,
        &artifacts_by_path,
        &links_by_file,
        &mut diagnostics,
    );
    validate_verification_records(
        &artifacts,
        &artifacts_by_path,
        &links_by_file,
        &mut diagnostics,
    )?;
    validate_source_references(&root, &requirement_ids, &mut diagnostics)?;

    diagnostics.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then(left.line.cmp(&right.line))
            .then(left.message.cmp(&right.message))
    });
    Ok(diagnostics)
}

fn collect_artifacts(root: &Path, diagnostics: &mut Vec<Diagnostic>) -> io::Result<Vec<Artifact>> {
    let mut artifacts = Vec::new();
    let mut seen_ids: HashMap<String, PathBuf> = HashMap::new();

    for kind in [
        ArtifactKind::Goal,
        ArtifactKind::Requirement,
        ArtifactKind::Adr,
    ] {
        let directory = root.join(".rdd").join(kind.directory());
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                diagnostics.push(Diagnostic::new(
                    directory,
                    None,
                    "required artifact directory is missing",
                ));
                continue;
            }
            Err(error) => return Err(error),
        };

        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file() || !is_markdown_file(&path) {
                continue;
            }

            let Some(id) = artifact_id_from_filename(&path, kind) else {
                diagnostics.push(Diagnostic::new(
                    &path,
                    None,
                    format!(
                        "filename must start with {}- followed by four digits and a description",
                        kind.prefix()
                    ),
                ));
                continue;
            };

            let canonical_path = fs::canonicalize(&path)?;
            if let Some(first_path) = seen_ids.insert(id.clone(), canonical_path.clone()) {
                diagnostics.push(Diagnostic::new(
                    &path,
                    None,
                    format!(
                        "duplicate artifact ID {id}; it is also used by {}",
                        first_path.display()
                    ),
                ));
            }

            let contents = fs::read_to_string(&path)?;
            match first_h1(&contents) {
                Some(heading) if heading.trim().starts_with(&format!("{id}:")) => {}
                Some(_) => diagnostics.push(Diagnostic::new(
                    &path,
                    None,
                    format!("first heading must start with `{id}:`"),
                )),
                None => diagnostics.push(Diagnostic::new(
                    &path,
                    None,
                    format!("artifact must have a first-level heading starting with `{id}:`"),
                )),
            }

            artifacts.push(Artifact {
                id,
                kind,
                path: canonical_path,
            });
        }
    }

    Ok(artifacts)
}

fn artifact_id_from_filename(path: &Path, kind: ArtifactKind) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let prefix = format!("{}-", kind.prefix());
    let remainder = stem.strip_prefix(&prefix)?;
    let sequence = remainder.get(..4)?;
    if sequence.len() != 4 || !sequence.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if remainder.as_bytes().get(4) != Some(&b'-') || remainder.len() <= 5 {
        return None;
    }
    Some(format!("{}-{sequence}", kind.prefix()))
}

fn first_h1(contents: &str) -> Option<String> {
    let mut title = None;
    for (event, _) in Parser::new(contents).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1,
                ..
            }) => title = Some(String::new()),
            Event::Text(text) | Event::Code(text) => {
                if let Some(title) = &mut title {
                    title.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(HeadingLevel::H1)) => return title,
            _ => {}
        }
    }
    None
}

fn is_markdown_file(path: &Path) -> bool {
    path.extension() == Some(OsStr::new("md"))
}

fn is_text_file_candidate(_path: &Path) -> bool {
    true
}

fn collect_files(
    root: &Path,
    predicate: fn(&Path) -> bool,
    skip_rdd: bool,
) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_files_in(root, root, predicate, skip_rdd, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_files_in(
    root: &Path,
    directory: &Path,
    predicate: fn(&Path) -> bool,
    skip_rdd: bool,
    files: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            let name = entry.file_name();
            if IGNORED_DIRECTORIES.iter().any(|ignored| name == *ignored)
                || (skip_rdd && path == root.join(".rdd"))
            {
                continue;
            }
            collect_files_in(root, &path, predicate, skip_rdd, files)?;
        } else if file_type.is_file() && predicate(&path) {
            files.push(fs::canonicalize(path)?);
        }
    }
    Ok(())
}

fn parse_markdown_links(contents: &str) -> Vec<(String, usize, usize)> {
    let parser = Parser::new(contents).into_offset_iter();
    let mut links = Vec::new();
    for (event, range) in parser {
        let destination = match event {
            Event::Start(Tag::Link { dest_url, .. })
            | Event::Start(Tag::Image { dest_url, .. }) => Some(dest_url.into_string()),
            _ => None,
        };
        if let Some(destination) = destination {
            let offset = range.start;
            let line = contents[..offset]
                .bytes()
                .filter(|byte| *byte == b'\n')
                .count()
                + 1;
            links.push((destination, line, offset));
        }
    }
    links
}

fn resolve_link(
    root: &Path,
    source: &Path,
    destination: String,
    line: usize,
    offset: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> io::Result<MarkdownLink> {
    let relative = is_relative_link(&destination);
    if !is_local_link(&destination) {
        return Ok(MarkdownLink {
            destination,
            offset,
            relative,
            target: None,
        });
    }

    let path_part = destination
        .find(['#', '?'])
        .map_or(destination.as_str(), |index| &destination[..index]);
    let candidate = if path_part.is_empty() {
        source.to_path_buf()
    } else if let Some(root_relative) = path_part.strip_prefix('/') {
        root.join(percent_decode(root_relative))
    } else {
        source
            .parent()
            .unwrap_or(root)
            .join(percent_decode(path_part))
    };

    let target = match fs::canonicalize(&candidate) {
        Ok(path) if path.starts_with(root) => Some(path),
        Ok(_) => {
            diagnostics.push(Diagnostic::new(
                source,
                Some(line),
                format!("local link escapes the project root: {destination}"),
            ));
            None
        }
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            diagnostics.push(Diagnostic::new(
                source,
                Some(line),
                format!("local link target does not exist: {destination}"),
            ));
            None
        }
        Err(error) => return Err(error),
    };

    Ok(MarkdownLink {
        destination,
        offset,
        relative,
        target,
    })
}

fn is_local_link(destination: &str) -> bool {
    if destination.starts_with("//") {
        return false;
    }
    let Some(colon) = destination.find(':') else {
        return true;
    };
    let first_separator = destination
        .find(['/', '?', '#'])
        .unwrap_or(destination.len());
    colon > first_separator
        || !destination[..colon]
            .chars()
            .enumerate()
            .all(|(index, character)| {
                if index == 0 {
                    character.is_ascii_alphabetic()
                } else {
                    character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.')
                }
            })
}

fn is_relative_link(destination: &str) -> bool {
    is_local_link(destination) && !destination.starts_with('/')
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            decoded.push(high * 16 + low);
            index += 3;
            continue;
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn validate_required_relationships(
    artifacts: &[Artifact],
    artifacts_by_path: &HashMap<PathBuf, ArtifactKind>,
    links_by_file: &HashMap<PathBuf, Vec<MarkdownLink>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for artifact in artifacts {
        let expected_kind = match artifact.kind {
            ArtifactKind::Goal => ArtifactKind::Requirement,
            ArtifactKind::Requirement => ArtifactKind::Goal,
            ArtifactKind::Adr => continue,
        };
        let has_required_link = links_by_file
            .get(&artifact.path)
            .into_iter()
            .flatten()
            .filter_map(|link| link.target.as_ref())
            .any(|target| artifacts_by_path.get(target) == Some(&expected_kind));

        if !has_required_link {
            let relation = match artifact.kind {
                ArtifactKind::Goal => "at least one requirement",
                ArtifactKind::Requirement => "at least one goal",
                ArtifactKind::Adr => unreachable!(),
            };
            diagnostics.push(Diagnostic::new(
                &artifact.path,
                None,
                format!("{} must link to {relation}", artifact.id),
            ));
        }
    }
}

fn validate_verification_records(
    artifacts: &[Artifact],
    artifacts_by_path: &HashMap<PathBuf, ArtifactKind>,
    links_by_file: &HashMap<PathBuf, Vec<MarkdownLink>>,
    diagnostics: &mut Vec<Diagnostic>,
) -> io::Result<()> {
    for artifact in artifacts
        .iter()
        .filter(|artifact| artifact.kind == ArtifactKind::Requirement)
    {
        let contents = fs::read_to_string(&artifact.path)?;
        let sections = verification_sections(&contents);
        if sections.is_empty() {
            diagnostics.push(Diagnostic::new(
                &artifact.path,
                None,
                format!("{} must contain a `## Verification` section", artifact.id),
            ));
            continue;
        }
        if sections.len() > 1 {
            diagnostics.push(Diagnostic::new(
                &artifact.path,
                None,
                "requirement must contain only one `## Verification` section",
            ));
        }

        let (start, end, line) = sections[0];
        let requirement_links = links_by_file.get(&artifact.path).into_iter().flatten();
        let has_goal_link = requirement_links.clone().any(|link| {
            link.target
                .as_ref()
                .and_then(|target| artifacts_by_path.get(target))
                == Some(&ArtifactKind::Goal)
        });
        let has_goal_link_before_verification = links_by_file
            .get(&artifact.path)
            .into_iter()
            .flatten()
            .any(|link| {
                link.offset < start
                    && link
                        .target
                        .as_ref()
                        .and_then(|target| artifacts_by_path.get(target))
                        == Some(&ArtifactKind::Goal)
            });
        if has_goal_link && !has_goal_link_before_verification {
            diagnostics.push(Diagnostic::new(
                &artifact.path,
                Some(line),
                "requirement must link to a goal before its `## Verification` section",
            ));
        }

        let body = &contents[start..end];
        let has_unverified =
            find_unverified_rationale(body, start, &contents, &artifact.path, diagnostics);

        let has_relative_evidence_link = links_by_file
            .get(&artifact.path)
            .into_iter()
            .flatten()
            .any(|link| {
                link.offset >= start
                    && link.offset < end
                    && link.relative
                    && !link.destination.is_empty()
                    && link
                        .target
                        .as_ref()
                        .is_some_and(|target| target != &artifact.path)
            });

        match (has_relative_evidence_link, has_unverified) {
            (true, false) | (false, true) => {}
            (true, true) => diagnostics.push(Diagnostic::new(
                &artifact.path,
                Some(line),
                "verification section must contain evidence links or an `Unverified:` rationale, not both",
            )),
            (false, false) => diagnostics.push(Diagnostic::new(
                &artifact.path,
                Some(line),
                "verification section needs a relative evidence link or an `Unverified:` rationale",
            )),
        }
    }
    Ok(())
}

fn verification_sections(contents: &str) -> Vec<(usize, usize, usize)> {
    let mut headings = Vec::new();
    let mut current_heading: Option<(HeadingLevel, usize, String)> = None;
    for (event, range) in Parser::new(contents).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                current_heading = Some((level, range.start, String::new()));
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some((_, _, title)) = &mut current_heading {
                    title.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(heading) = current_heading.take() {
                    headings.push(heading);
                }
            }
            _ => {}
        }
    }

    let mut sections = Vec::new();
    for (index, (level, heading_offset, title)) in headings.iter().enumerate() {
        if *level != HeadingLevel::H2 || title.trim() != "Verification" {
            continue;
        }

        let line_start = contents[..*heading_offset]
            .rfind('\n')
            .map_or(0, |newline| newline + 1);
        let start = contents[*heading_offset..]
            .find('\n')
            .map_or(contents.len(), |newline| *heading_offset + newline + 1);
        let end = headings[index + 1..]
            .iter()
            .find(|(next_level, _, _)| heading_level_number(*next_level) <= 2)
            .map_or(contents.len(), |(_, next_offset, _)| {
                contents[..*next_offset]
                    .rfind('\n')
                    .map_or(0, |newline| newline + 1)
            });
        let line_number = contents[..line_start]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count()
            + 1;
        sections.push((start, end, line_number));
    }
    sections
}

fn heading_level_number(level: HeadingLevel) -> usize {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn find_unverified_rationale(
    body: &str,
    body_offset: usize,
    contents: &str,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let mut has_unverified = false;
    let mut fence: Option<(u8, usize)> = None;
    let mut offset = body_offset;
    for line in body.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        let leading_spaces = trimmed.bytes().take_while(|byte| *byte == b' ').count();
        let marker = &trimmed.as_bytes()[leading_spaces..];
        let fence_character = marker.first().copied();
        let fence_length = fence_character
            .filter(|character| matches!(character, b'`' | b'~'))
            .map(|character| marker.iter().take_while(|byte| **byte == character).count())
            .unwrap_or(0);

        if let Some((open_character, open_length)) = fence {
            if leading_spaces <= 3
                && fence_character == Some(open_character)
                && fence_length >= open_length
            {
                fence = None;
            }
            offset += line.len();
            continue;
        }
        if leading_spaces <= 3 && fence_length >= 3 {
            fence = Some((fence_character.unwrap(), fence_length));
            offset += line.len();
            continue;
        }
        if leading_spaces >= 4 {
            offset += line.len();
            continue;
        }

        let note = trimmed.trim().trim_start_matches("- ").trim();
        if let Some(reason) = note.strip_prefix("Unverified:") {
            if reason.trim().is_empty() {
                let line_number = contents[..offset]
                    .bytes()
                    .filter(|byte| *byte == b'\n')
                    .count()
                    + 1;
                diagnostics.push(Diagnostic::new(
                    path,
                    Some(line_number),
                    "`Unverified:` must be followed by a non-empty rationale",
                ));
            } else {
                has_unverified = true;
            }
        }
        offset += line.len();
    }
    has_unverified
}

fn validate_source_references(
    root: &Path,
    requirement_ids: &HashSet<&str>,
    diagnostics: &mut Vec<Diagnostic>,
) -> io::Result<()> {
    for path in collect_files(root, is_text_file_candidate, true)? {
        let bytes = fs::read(&path)?;
        if bytes.contains(&0) {
            continue;
        }
        let Ok(contents) = String::from_utf8(bytes) else {
            continue;
        };
        for (line_index, line) in contents.lines().enumerate() {
            let mut search_from = 0;
            while let Some(relative_position) = line[search_from..].find(TRACE_MARKER_PREFIX) {
                let marker_start = search_from + relative_position;
                let mut remainder = &line[marker_start + TRACE_MARKER_PREFIX.len()..];
                let whitespace = remainder.len() - remainder.trim_start().len();
                remainder = &remainder[whitespace..];
                let token_len = remainder
                    .find(|character: char| {
                        !(character.is_ascii_alphanumeric() || character == '-')
                    })
                    .unwrap_or(remainder.len());
                let id = &remainder[..token_len];
                if !is_requirement_id(id) {
                    diagnostics.push(Diagnostic::new(
                        &path,
                        Some(line_index + 1),
                        "trace marker must use the stable requirement ID format defined by REQ-0009",
                    ));
                } else if !requirement_ids.contains(id) {
                    diagnostics.push(Diagnostic::new(
                        &path,
                        Some(line_index + 1),
                        format!("trace marker references unknown requirement {id}"),
                    ));
                }
                let advance = if token_len == 0 {
                    remainder.chars().next().map_or(1, char::len_utf8)
                } else {
                    token_len
                };
                search_from = marker_start + TRACE_MARKER_PREFIX.len() + whitespace + advance;
                if search_from >= line.len() {
                    break;
                }
            }
        }
    }
    Ok(())
}

fn is_requirement_id(id: &str) -> bool {
    id.strip_prefix("REQ-")
        .is_some_and(|sequence| sequence.len() == 4 && sequence.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEMP_ID: AtomicUsize = AtomicUsize::new(0);

    struct Fixture {
        root: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let root =
                std::env::temp_dir().join(format!("rdd-checker-test-{}-{id}", std::process::id()));
            fs::create_dir_all(root.join(".rdd/goals")).unwrap();
            fs::create_dir_all(root.join(".rdd/requirements")).unwrap();
            fs::create_dir_all(root.join(".rdd/adrs")).unwrap();
            fs::create_dir_all(root.join("tests")).unwrap();
            fs::write(
                root.join(".rdd/goals/G-0001-test-goal.md"),
                "# G-0001: Test goal\n\n## Requirements\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n",
            )
            .unwrap();
            fs::write(
                root.join(".rdd/requirements/REQ-0001-test.md"),
                "# REQ-0001: Test requirement\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Verification\n\n[Evidence](../../tests/check.rs)\n",
            )
            .unwrap();
            fs::write(
                root.join(".rdd/adrs/ADR-0001-test.md"),
                "# ADR-0001: Test decision\n",
            )
            .unwrap();
            fs::write(root.join("tests/check.rs"), "// RDD: REQ-0001\n").unwrap();
            Self { root }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }

    #[test]
    fn accepts_valid_artifacts_and_source_references() {
        let fixture = Fixture::new();
        assert!(validate(&fixture.root).unwrap().is_empty());
    }

    #[test]
    fn reports_unresolved_links_and_trace_ids() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/requirements/REQ-0001-test.md"),
            "# REQ-0001: Test requirement\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Verification\n\n[Evidence](../../tests/missing.rs)\n",
        )
        .unwrap();
        fs::write(
            fixture.root.join("tests/check.cob"),
            format!("// {}: REQ-9999\n", "RDD"),
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("target does not exist"))
        );
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("unknown requirement REQ-9999"))
        );
    }

    #[test]
    fn reports_malformed_unicode_trace_markers_without_panicking() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join("tests/check.rs"),
            format!("// {}: é\n", "RDD"),
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("stable requirement ID format"))
        );
    }

    #[test]
    fn reports_unknown_trace_markers_in_markdown_files() {
        let fixture = Fixture::new();
        fs::create_dir_all(fixture.root.join("docs")).unwrap();
        fs::write(
            fixture.root.join("docs/trace.md"),
            format!("// {}: REQ-9999\n", "RDD"),
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("unknown requirement REQ-9999")
                && diagnostic.path.ends_with("docs/trace.md")
        }));
    }

    #[test]
    fn requires_verification_record_or_non_empty_rationale() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/requirements/REQ-0001-test.md"),
            "# REQ-0001: Test requirement\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Verification\n\nUnverified:\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("non-empty rationale"))
        );
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("needs a relative evidence link or an `Unverified:` rationale")
        }));
    }

    #[test]
    fn requires_goal_link_before_verification_section() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/requirements/REQ-0001-test.md"),
            "# REQ-0001: Test requirement\n\n## Verification\n\n[Evidence](../../tests/check.rs)\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("must link to a goal before its `## Verification` section")
        }));
    }

    #[test]
    fn does_not_accept_code_examples_as_verification_records() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/requirements/REQ-0001-test.md"),
            "# REQ-0001: Test requirement\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Verification\n\n```text\nUnverified: example only\n```\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("needs a relative evidence link or an `Unverified:` rationale")
        }));
    }

    #[test]
    fn ignores_links_inside_fenced_code_blocks() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join("README.md"),
            "```markdown\n[example](missing.md)\n```\n",
        )
        .unwrap();

        assert!(validate(&fixture.root).unwrap().is_empty());
    }

    #[test]
    fn rejects_links_that_escape_project_root() {
        let fixture = Fixture::new();
        fs::write(fixture.root.join("README.md"), "[outside](../../)\n").unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("escapes the project root"))
        );
    }

    #[test]
    fn requires_goal_to_link_to_a_requirement() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/goals/G-0001-test-goal.md"),
            "# G-0001: Test goal\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("must link to at least one requirement")
        }));
    }

    #[test]
    fn ignores_fake_artifact_headings_in_code_blocks() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/goals/G-0001-test-goal.md"),
            "```markdown\n# G-9999: Example only\n```\n\n# G-0001: Test goal\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n",
        )
        .unwrap();

        assert!(validate(&fixture.root).unwrap().is_empty());
    }

    #[test]
    fn validates_repository_artifacts() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let diagnostics = validate(root).unwrap();
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    }
}
