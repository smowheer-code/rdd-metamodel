// RDD: REQ-0007

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

mod overview;
mod records;

pub use overview::overview;

/// Directories that are never scanned, even when Git does not ignore them.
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
    label: String,
    line: usize,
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
    let traceable_ids: HashSet<_> = artifacts
        .iter()
        .filter(|artifact| artifact.kind != ArtifactKind::Goal)
        .map(|artifact| artifact.id.as_str())
        .collect();

    let mut markdown_paths = collect_files(&root, true)?;
    markdown_paths.extend(collect_files(&root.join(".rdd"), false)?);
    markdown_paths.retain(|path| is_markdown_file(path));
    let mut links_by_file = HashMap::new();
    for path in markdown_paths {
        let contents = read_text(&path)?.0;
        let links = parse_markdown_links(&contents);
        let resolved_links = links
            .into_iter()
            .map(|(destination, label, line, offset)| {
                resolve_link(
                    &root,
                    &path,
                    destination,
                    label,
                    line,
                    offset,
                    &mut diagnostics,
                )
            })
            .collect::<io::Result<Vec<_>>>()?;
        links_by_file.insert(path, resolved_links);
    }

    validate_index(&root, &artifacts, &links_by_file, &mut diagnostics);
    validate_artifact_link_labels(&artifacts, &links_by_file, &mut diagnostics);
    validate_required_relationships(
        &artifacts,
        &artifacts_by_path,
        &links_by_file,
        &mut diagnostics,
    );
    records::validate_records(&root, &artifacts, &links_by_file, &mut diagnostics)?;
    validate_source_references(&root, &traceable_ids, &mut diagnostics)?;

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
            if entry.file_type()?.is_dir() {
                for nested in collect_files(&path, false)? {
                    if is_markdown_file(&nested) {
                        diagnostics.push(Diagnostic::new(
                            nested,
                            None,
                            format!(
                                "artifact must be directly inside `.rdd/{}`, not in a subdirectory",
                                kind.directory()
                            ),
                        ));
                    }
                }
                continue;
            }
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

            let (contents, is_utf8) = read_text(&path)?;
            if !is_utf8 {
                diagnostics.push(Diagnostic::new(&path, None, "artifact must be valid UTF-8"));
            }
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
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

/// Reads a file without its byte-order mark, and says whether it was valid UTF-8.
/// Invalid bytes are replaced so that one badly encoded file cannot stop a run.
fn read_text(path: &Path) -> io::Result<(String, bool)> {
    let bytes = fs::read(path)?;
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    Ok(match String::from_utf8_lossy(bytes) {
        Cow::Borrowed(text) => (text.to_owned(), true),
        Cow::Owned(text) => (text, false),
    })
}

/// Collects the files under `directory`. A project scan leaves out `.rdd` and
/// whatever the project's `.gitignore` files exclude; personal Git settings are
/// not used, so that everyone gets the same result.
fn collect_files(directory: &Path, is_project_scan: bool) -> io::Result<Vec<PathBuf>> {
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let rdd = directory.join(".rdd");
    let walk = WalkBuilder::new(directory)
        .standard_filters(false)
        .git_ignore(is_project_scan)
        .require_git(false)
        .filter_entry(move |entry| {
            let is_directory = entry.file_type().is_some_and(|kind| kind.is_dir());
            let is_ignored = is_directory
                && entry.depth() > 0
                && IGNORED_DIRECTORIES
                    .iter()
                    .any(|ignored| entry.file_name() == *ignored);
            !(is_project_scan && (is_ignored || entry.path() == rdd))
        })
        .build();

    let mut files = Vec::new();
    for entry in walk {
        let entry = entry.map_err(io::Error::other)?;
        if entry.file_type().is_some_and(|kind| kind.is_file()) {
            files.push(fs::canonicalize(entry.path())?);
        }
    }
    files.sort();
    Ok(files)
}

fn parse_markdown_links(contents: &str) -> Vec<(String, String, usize, usize)> {
    let parser = Parser::new(contents).into_offset_iter();
    let mut links = Vec::new();
    let mut open_links: Vec<(String, String, usize, usize)> = Vec::new();
    for (event, range) in parser {
        match event {
            Event::Start(Tag::Link { dest_url, .. })
            | Event::Start(Tag::Image { dest_url, .. }) => {
                let offset = range.start;
                let line = contents[..offset]
                    .bytes()
                    .filter(|byte| *byte == b'\n')
                    .count()
                    + 1;
                open_links.push((dest_url.into_string(), String::new(), line, offset));
            }
            Event::Text(text) | Event::Code(text) => {
                for (_, label, _, _) in &mut open_links {
                    label.push_str(&text);
                }
            }
            Event::End(TagEnd::Link) | Event::End(TagEnd::Image) => {
                if let Some(link) = open_links.pop() {
                    links.push(link);
                }
            }
            _ => {}
        }
    }
    links
}

fn resolve_link(
    root: &Path,
    source: &Path,
    destination: String,
    label: String,
    line: usize,
    offset: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> io::Result<MarkdownLink> {
    let relative = is_relative_link(&destination);
    if !is_local_link(&destination) {
        return Ok(MarkdownLink {
            label,
            line,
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
        Ok(path) if path.starts_with(root) => {
            if let Some(fragment) = markdown_fragment(&destination)
                && is_markdown_file(&path)
            {
                let contents = read_text(&path)?.0;
                let anchors = markdown_heading_anchors(&contents);
                if !anchors.contains(&percent_decode(fragment)) {
                    diagnostics.push(Diagnostic::new(
                        source,
                        Some(line),
                        format!("Markdown heading fragment does not exist: {destination}"),
                    ));
                }
            }
            Some(path)
        }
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
        label,
        line,
        offset,
        relative,
        target,
    })
}

fn markdown_fragment(destination: &str) -> Option<&str> {
    destination
        .split_once('#')
        .map(|(_, fragment)| fragment.split('?').next().unwrap_or(fragment))
        .filter(|fragment| !fragment.is_empty())
}

fn markdown_heading_anchors(contents: &str) -> HashSet<String> {
    let mut anchors = HashSet::new();
    let mut heading: Option<String> = None;
    for (event, _) in Parser::new(contents).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { .. }) => heading = Some(String::new()),
            Event::Html(html) | Event::InlineHtml(html) => {
                anchors.extend(html_anchors(&html));
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some(heading) = &mut heading {
                    heading.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(heading) = heading.take() {
                    let base = heading_slug(&heading);
                    let mut slug = base.clone();
                    let mut suffix = 1;
                    while anchors.contains(&slug) {
                        slug = format!("{base}-{suffix}");
                        suffix += 1;
                    }
                    anchors.insert(slug);
                }
            }
            _ => {}
        }
    }
    anchors
}

/// Finds the values of `id` and `name` attributes in a piece of HTML.
fn html_anchors(html: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    for attribute in [" id=", " name="] {
        for (index, _) in html.match_indices(attribute) {
            let value = &html[index + attribute.len()..];
            if let Some(quote) = value.chars().next().filter(|c| matches!(c, '"' | '\''))
                && let Some((anchor, _)) = value[1..].split_once(quote)
            {
                anchors.push(anchor.to_owned());
            }
        }
    }
    anchors
}

/// Follows GitHub: drop punctuation, then turn each space into a hyphen.
fn heading_slug(heading: &str) -> String {
    heading
        .trim()
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|character| match character {
            ' ' => Some('-'),
            '_' | '-' => Some(character),
            _ => character.is_alphanumeric().then_some(character),
        })
        .collect()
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
    let ids_by_path: HashMap<_, _> = artifacts
        .iter()
        .map(|artifact| (artifact.path.as_path(), artifact.id.as_str()))
        .collect();
    for artifact in artifacts {
        let expected_kind = match artifact.kind {
            ArtifactKind::Goal => ArtifactKind::Requirement,
            ArtifactKind::Requirement => ArtifactKind::Goal,
            ArtifactKind::Adr => continue,
        };
        let links = links_by_file.get(&artifact.path).into_iter().flatten();
        let mut has_required_link = false;
        for link in links {
            let Some(target) = link.target.as_ref() else {
                continue;
            };
            if artifacts_by_path.get(target) != Some(&expected_kind) {
                continue;
            }
            has_required_link = true;
            let reciprocal = links_by_file
                .get(target)
                .into_iter()
                .flatten()
                .any(|back_link| back_link.target.as_ref() == Some(&artifact.path));
            if !reciprocal {
                let target_id = ids_by_path
                    .get(target.as_path())
                    .unwrap_or(&"unknown artifact");
                diagnostics.push(Diagnostic::new(
                    &artifact.path,
                    Some(link.line),
                    format!(
                        "link to {target_id} is not reciprocal; the target must link back to {}",
                        artifact.id
                    ),
                ));
            }
        }

        if !has_required_link && artifact.kind == ArtifactKind::Requirement {
            diagnostics.push(Diagnostic::new(
                &artifact.path,
                None,
                format!("{} must link to at least one goal", artifact.id),
            ));
        }
    }
}

fn validate_index(
    root: &Path,
    artifacts: &[Artifact],
    links_by_file: &HashMap<PathBuf, Vec<MarkdownLink>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let index = root.join(".rdd/README.md");
    let Some(links) = links_by_file.get(&index) else {
        diagnostics.push(Diagnostic::new(index, None, "artifact index is missing"));
        return;
    };
    let indexed: HashSet<_> = links
        .iter()
        .filter_map(|link| link.target.as_deref())
        .collect();
    for artifact in artifacts {
        if !indexed.contains(artifact.path.as_path()) {
            diagnostics.push(Diagnostic::new(
                &artifact.path,
                None,
                format!(
                    "{} is not linked from the index `.rdd/README.md`",
                    artifact.id
                ),
            ));
        }
    }
}

fn validate_artifact_link_labels(
    artifacts: &[Artifact],
    links_by_file: &HashMap<PathBuf, Vec<MarkdownLink>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let ids_by_path: HashMap<_, _> = artifacts
        .iter()
        .map(|artifact| (artifact.path.as_path(), artifact.id.as_str()))
        .collect();
    for (source, links) in links_by_file {
        for link in links {
            let Some(target) = link.target.as_deref() else {
                continue;
            };
            let Some(target_id) = ids_by_path.get(target) else {
                continue;
            };
            let Some(label_id) = link
                .label
                .split(|character: char| !character.is_ascii_alphanumeric() && character != '-')
                .find(|token| {
                    token.starts_with("G-")
                        || token.starts_with("REQ-")
                        || token.starts_with("ADR-")
                })
            else {
                continue;
            };
            if label_id != *target_id {
                diagnostics.push(Diagnostic::new(
                    source,
                    Some(link.line),
                    format!("artifact link ID {label_id} does not match target {target_id}"),
                ));
            }
        }
    }
}

fn validate_source_references(
    root: &Path,
    traceable_ids: &HashSet<&str>,
    diagnostics: &mut Vec<Diagnostic>,
) -> io::Result<()> {
    for path in collect_files(root, true)? {
        let bytes = fs::read(&path)?;
        if bytes.contains(&0) {
            continue;
        }
        let Ok(contents) = String::from_utf8(bytes) else {
            continue;
        };
        let is_markdown = is_markdown_file(&path);
        let mut markdown_fence: Option<(u8, usize)> = None;
        for (line_index, line) in contents.lines().enumerate() {
            if is_markdown {
                let leading_spaces = line.bytes().take_while(|byte| *byte == b' ').count();
                let fence = line.as_bytes().get(leading_spaces..).and_then(|bytes| {
                    let character = *bytes.first()?;
                    if !matches!(character, b'`' | b'~') {
                        return None;
                    }
                    let length = bytes.iter().take_while(|byte| **byte == character).count();
                    Some((character, length, &bytes[length..]))
                });
                if let Some((open_character, open_length)) = markdown_fence {
                    if leading_spaces <= 3
                        && fence.is_some_and(|(character, length, trailing)| {
                            character == open_character
                                && length >= open_length
                                && trailing.iter().all(u8::is_ascii_whitespace)
                        })
                    {
                        markdown_fence = None;
                    }
                    continue;
                }
                if leading_spaces <= 3 && fence.is_some_and(|(_, length, _)| length >= 3) {
                    markdown_fence = fence.map(|(character, length, _)| (character, length));
                    continue;
                }
            }
            for (marker_start, _) in line.match_indices(TRACE_MARKER_PREFIX) {
                let declaration = line[marker_start + TRACE_MARKER_PREFIX.len()..].trim_start();
                if !is_trace_marker(line, marker_start, declaration, is_markdown) {
                    continue;
                }
                let ids = declared_ids(declaration);
                if ids.is_empty() {
                    diagnostics.push(Diagnostic::new(
                        &path,
                        Some(line_index + 1),
                        "trace marker must name a requirement or ADR, such as `REQ-0001`",
                    ));
                }
                for id in ids {
                    let message = if !is_traceable_id(id) {
                        format!("trace marker must name a requirement or ADR, not `{id}`")
                    } else if !traceable_ids.contains(id) {
                        format!("trace marker references unknown artifact {id}")
                    } else {
                        continue;
                    };
                    diagnostics.push(Diagnostic::new(&path, Some(line_index + 1), message));
                }
            }
        }
    }
    Ok(())
}

/// Decides whether marker text is a declaration, as REQ-0009 defines it.
fn is_trace_marker(line: &str, marker_start: usize, declaration: &str, is_markdown: bool) -> bool {
    let before = &line[..marker_start];
    if before
        .chars()
        .next_back()
        .is_some_and(|character| character.is_ascii_alphanumeric() || character == '_')
    {
        return false;
    }
    let comment_tokens: &[&str] = if is_markdown {
        &["<!--"]
    } else {
        &["//", "#", "--", "/*", "*", "<!--", ";", "*>"]
    };

    let text = before.trim();
    if comment_tokens.iter().any(|token| text.starts_with(token)) {
        return true;
    }
    // A comment after code: the token stands alone directly before the marker.
    if text
        .rsplit(char::is_whitespace)
        .next()
        .is_some_and(|word| comment_tokens.contains(&word))
    {
        return true;
    }
    // A docstring line. Unlike a comment, it must already look like an ID, so
    // that a configuration key with the same name is left alone.
    let is_docstring = matches!(text, "" | "\"\"\"" | "\'\'\'");
    !is_markdown && is_docstring && looks_like_artifact_id(first_word(declaration))
}

/// Reads the IDs after a marker. Commas and spaces separate them, a criterion
/// such as `AC-1` may follow an ID, and any other word ends the list.
fn declared_ids(declaration: &str) -> Vec<&str> {
    let mut ids = Vec::new();
    let mut rest = declaration;
    loop {
        rest = rest.trim_start_matches([',', ' ', '\t']);
        let word = first_word(rest);
        if looks_like_artifact_id(word) {
            ids.push(word);
        } else if !(word.starts_with("AC-") && !ids.is_empty()) {
            return ids;
        }
        rest = &rest[word.len()..];
    }
}

fn first_word(text: &str) -> &str {
    let end = text
        .find(|character: char| !(character.is_ascii_alphanumeric() || character == '-'))
        .unwrap_or(text.len());
    &text[..end]
}

fn looks_like_artifact_id(word: &str) -> bool {
    ["G-", "REQ-", "ADR-"]
        .iter()
        .any(|prefix| word.starts_with(prefix))
}

fn is_traceable_id(id: &str) -> bool {
    id.strip_prefix("REQ-")
        .or_else(|| id.strip_prefix("ADR-"))
        .is_some_and(|sequence| sequence.len() == 4 && sequence.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const REQUIREMENT: &str = "# REQ-0001: Test requirement\n\n## Status\n\nProposed\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Acceptance criteria\n\n- AC-1: It works\n\n## Verification\n\n- AC-1: Test `check` in [Evidence](../../tests/check.rs)\n";

    /// Validates a project whose only requirement has the given contents.
    fn requirement_messages(contents: &str) -> Vec<String> {
        let fixture = Fixture::new();
        fs::write(fixture.root.join("tests/empty.rs"), "").unwrap();
        fs::write(
            fixture.root.join(".rdd/requirements/REQ-0001-test.md"),
            contents,
        )
        .unwrap();
        validate(&fixture.root)
            .unwrap()
            .into_iter()
            .map(|diagnostic| diagnostic.message)
            .collect()
    }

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
                "# G-0001: Test goal\n\n## Status\n\nProposed\n\n## Requirements\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n",
            )
            .unwrap();
            fs::write(
                root.join(".rdd/requirements/REQ-0001-test.md"),
                "# REQ-0001: Test requirement\n\n## Status\n\nProposed\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Acceptance criteria\n\n- AC-1: It works\n\n## Verification\n\n- AC-1: Test `check` in [Evidence](../../tests/check.rs)\n",
            )
            .unwrap();
            fs::write(
                root.join(".rdd/adrs/ADR-0001-test.md"),
                "# ADR-0001: Test decision\n\n## Status\n\nProposed\n\n## Related\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n",
            )
            .unwrap();
            fs::write(
                root.join(".rdd/README.md"),
                "[G-0001](goals/G-0001-test-goal.md)\n[REQ-0001](requirements/REQ-0001-test.md)\n[ADR-0001](adrs/ADR-0001-test.md)\n",
            )
            .unwrap();
            fs::write(
                root.join("tests/check.rs"),
                "// RDD: REQ-0001\nfn check() {}\n",
            )
            .unwrap();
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
            "# REQ-0001: Test requirement\n\n## Status\n\nProposed\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Acceptance criteria\n\n- AC-1: It works\n\n## Verification\n\n- AC-1: Test `check` in [Evidence](../../tests/missing.rs)\n",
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
                .any(|diagnostic| diagnostic.message.contains("unknown artifact REQ-9999"))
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
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("must name a requirement or ADR")
        }));
    }

    #[test]
    fn reports_unknown_trace_markers_in_markdown_files() {
        let fixture = Fixture::new();
        fs::create_dir_all(fixture.root.join("docs")).unwrap();
        fs::write(
            fixture.root.join("docs/trace.md"),
            format!("<!-- {}: REQ-9999 -->\n", "RDD"),
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.message.contains("unknown artifact REQ-9999")
                && diagnostic.path.ends_with("docs/trace.md")
        }));
    }

    #[test]
    fn requires_a_reason_for_unverified_criteria() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/requirements/REQ-0001-test.md"),
            "# REQ-0001: Test requirement\n\n## Status\n\nProposed\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Acceptance criteria\n\n- AC-1: It works\n\n## Verification\n\n- AC-1: Unverified:\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("non-empty rationale"))
        );
    }

    #[test]
    fn requires_goal_link_before_verification_section() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/requirements/REQ-0001-test.md"),
            "# REQ-0001: Test requirement\n\n## Status\n\nProposed\n\n## Acceptance criteria\n\n- AC-1: It works\n\n## Verification\n\n- AC-1: Test `check` in [Evidence](../../tests/check.rs)\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n",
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
            "# REQ-0001: Test requirement\n\n## Status\n\nProposed\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Acceptance criteria\n\n- AC-1: It works\n\n## Verification\n\n```text\n- AC-1: Unverified: example only\n```\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.message.contains("AC-1 needs a record") })
        );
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
    fn validates_markdown_heading_fragments_and_duplicate_slugs() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join("README.md"),
            "# First Heading\n\n# First Heading\n\n# First Heading-1\n\n[one](README.md#first-heading)\n[two](README.md#first-heading-1)\n[three](README.md#first-heading-1-1)\n",
        )
        .unwrap();

        assert!(validate(&fixture.root).unwrap().is_empty());
    }

    #[test]
    fn reports_missing_markdown_heading_fragments() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join("README.md"),
            "# Existing Heading\n\n[missing](README.md#not-here)\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("Markdown heading fragment does not exist")
        }));
    }

    #[test]
    fn rejects_artifact_link_labels_that_disagree_with_the_target() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/goals/G-0001-test-goal.md"),
            "# G-0001: Test goal\n\n## Status\n\nProposed\n\n## Related\n\n[REQ-0002](../requirements/REQ-0001-test.md)\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.message.contains("artifact link ID REQ-0002")
                && diagnostic.message.contains("target REQ-0001")
        }));
    }

    #[test]
    fn requires_goal_requirement_links_to_be_reciprocal() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/goals/G-0002-other-goal.md"),
            "# G-0002: Other goal\n\n## Status\n\nProposed\n\n## Related\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n",
        )
        .unwrap();
        fs::write(
            fixture.root.join(".rdd/requirements/REQ-0001-test.md"),
            "# REQ-0001: Test requirement\n\n## Status\n\nProposed\n\n## Goal\n\n[G-0002](../goals/G-0002-other-goal.md)\n\n## Acceptance criteria\n\n- AC-1: It works\n\n## Verification\n\n- AC-1: Test `check` in [Evidence](../../tests/check.rs)\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("link to REQ-0001 is not reciprocal")
        }));
    }

    #[test]
    fn ignores_trace_marker_text_outside_comment_lines() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join("tests/check.rs"),
            "let url = \"https://example.test/RDD: REQ-9999\";\n// NOTRDD: REQ-9999\nfn check() {}\n",
        )
        .unwrap();

        assert!(validate(&fixture.root).unwrap().is_empty());
    }

    #[test]
    fn ignores_markdown_headings_that_look_like_trace_markers() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join("README.md"),
            "# RDD: REQ-9999\n\nA prose URL: https://example.test/RDD: REQ-9999\n\n```html\n<!-- RDD: REQ-9999 -->\n```\n",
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
    fn accepts_a_goal_without_requirements() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/goals/G-0002-new.md"),
            "# G-0002: New goal\n\n## Status\n\nProposed\n",
        )
        .unwrap();

        let mut index = fs::read_to_string(fixture.root.join(".rdd/README.md")).unwrap();
        index.push_str("[G-0002](goals/G-0002-new.md)\n");
        fs::write(fixture.root.join(".rdd/README.md"), index).unwrap();
        assert!(validate(&fixture.root).unwrap().is_empty());
    }

    #[test]
    fn requires_requirements_to_link_to_a_goal() {
        let messages =
            requirement_messages(&REQUIREMENT.replace("../goals/G-0001-test-goal.md", "#goal"));
        assert!(
            messages
                .iter()
                .any(|message| message == "REQ-0001 must link to at least one goal")
        );
    }

    #[test]
    fn reports_duplicate_and_misnamed_artifacts() {
        let fixture = Fixture::new();
        let requirements = fixture.root.join(".rdd/requirements");
        fs::write(requirements.join("REQ-0001-copy.md"), REQUIREMENT).unwrap();
        fs::write(
            requirements.join("G-0002-misplaced.md"),
            "# G-0002: Misplaced\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        for expected in [
            "duplicate artifact ID REQ-0001",
            "filename must start with REQ-",
        ] {
            assert!(
                diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.message.contains(expected)),
                "{expected}"
            );
        }
    }

    /// Validates a valid project after adding or replacing the given files.
    fn messages_with(files: &[(&str, &[u8])]) -> Vec<String> {
        let fixture = Fixture::new();
        for (path, contents) in files {
            let path = fixture.root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        validate(&fixture.root)
            .unwrap()
            .into_iter()
            .map(|diagnostic| diagnostic.message)
            .collect()
    }

    #[test]
    fn checks_markers_in_trailing_comments_and_docstrings() {
        for source in [
            "run(); // @: REQ-9999\n",
            "run()  # @: REQ-9999\n",
            "\"\"\"RDD: REQ-9999\"\"\"\n",
            "\"\"\"\nRDD: REQ-9999\n\"\"\"\n",
            "    '''RDD: REQ-9999\n",
        ] {
            let source = source.replace('@', "RDD");
            assert_eq!(
                messages_with(&[("src/a.py", source.as_bytes())]),
                ["trace marker references unknown artifact REQ-9999"],
                "{source}"
            );
        }
    }

    #[test]
    fn ignores_marker_text_in_strings_and_configuration() {
        for source in [
            "let text = \"// RDD: REQ-9999\";\n",
            "let text = \"a\\n# RDD: REQ-9999\";\n",
            "print(\"RDD: REQ-9999\")\n",
            "RDD: enabled\n",
        ] {
            assert!(
                messages_with(&[("src/a.txt", source.as_bytes())]).is_empty(),
                "{source}"
            );
        }
    }

    #[test]
    fn checks_every_id_in_a_marker() {
        for ids in [
            "REQ-0001, REQ-9999",
            "REQ-0001 REQ-9999",
            "REQ-0001 AC-1, REQ-9999",
            "ADR-0001, REQ-9999 explained",
        ] {
            assert_eq!(
                messages_with(&[("src/a.rs", format!("// {}: {ids}\n", "RDD").as_bytes())]),
                ["trace marker references unknown artifact REQ-9999"],
                "{ids}"
            );
        }
    }

    #[test]
    fn markers_can_name_an_adr_but_not_a_goal() {
        assert!(messages_with(&[("src/a.rs", b"// RDD: ADR-0001\n")]).is_empty());
        assert_eq!(
            messages_with(&[("src/a.rs", b"// RDD: ADR-9999\n")]),
            ["trace marker references unknown artifact ADR-9999"]
        );
        assert_eq!(messages_with(&[("src/a.rs", b"// RDD: G-0001\n")]).len(), 1);
    }

    #[test]
    fn requires_every_artifact_in_the_index() {
        assert_eq!(
            messages_with(&[(".rdd/README.md", b"[G-0001](goals/G-0001-test-goal.md)\n")]),
            [
                "ADR-0001 is not linked from the index `.rdd/README.md`",
                "REQ-0001 is not linked from the index `.rdd/README.md`"
            ]
        );
    }

    #[test]
    fn reports_a_missing_index_once() {
        let fixture = Fixture::new();
        fs::remove_file(fixture.root.join(".rdd/README.md")).unwrap();
        let diagnostics = validate(&fixture.root).unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "artifact index is missing");
    }

    #[test]
    fn reports_artifacts_in_subdirectories() {
        assert_eq!(
            messages_with(&[(".rdd/requirements/auth/REQ-0002-login.md", b"# Login\n")]),
            ["artifact must be directly inside `.rdd/requirements`, not in a subdirectory"]
        );
    }

    #[test]
    fn checks_links_around_images() {
        assert_eq!(
            messages_with(&[("README.md", b"[![badge](tests/check.rs)](missing.md)\n")]),
            ["local link target does not exist: missing.md"]
        );
    }

    #[test]
    fn continues_past_files_that_are_not_utf8() {
        assert_eq!(
            messages_with(&[("old.md", b"caf\xe9 [a](missing.md)\n")]),
            ["local link target does not exist: missing.md"]
        );
        let artifact: Vec<u8> = REQUIREMENT
            .replace("It works", "It w@rks")
            .bytes()
            .map(|byte| if byte == b'@' { 0xe9 } else { byte })
            .collect();
        assert_eq!(
            messages_with(&[(".rdd/requirements/REQ-0001-test.md", &artifact)]),
            ["artifact must be valid UTF-8"]
        );
    }

    #[test]
    fn accepts_artifacts_with_a_byte_order_mark() {
        let artifact = format!("\u{feff}{REQUIREMENT}");
        assert!(requirement_messages(&artifact).is_empty());
    }

    #[test]
    fn skips_git_ignored_files_but_not_artifacts() {
        let broken = b"[a](missing.md)\n";
        assert!(
            messages_with(&[
                (".gitignore", b".venv/\n"),
                (".venv/x/README.md", broken),
                (".venv/x/a.py", b"# RDD: REQ-9999\n"),
            ])
            .is_empty()
        );
        assert_eq!(
            messages_with(&[(".gitignore", b".rdd/\n"), (".rdd/notes.md", broken)]),
            ["local link target does not exist: missing.md"]
        );
    }

    #[test]
    fn accepts_heading_links_as_github_generates_them() {
        let page = "# A & B\n\n## Foo - bar\n\n## C++ / `code_name`\n\n<a id=\"here\"></a>\n\n[1](#a--b) [2](#foo---bar) [3](#c--code_name) [4](#here)\n";
        let messages = messages_with(&[("README.md", page.as_bytes())]);
        assert!(messages.is_empty(), "{messages:?}");
        assert_eq!(
            messages_with(&[("README.md", b"# A & B\n\n[1](#a-b)\n")]).len(),
            1
        );
    }

    #[test]
    fn accepts_every_status_form() {
        for status in [
            "Proposed",
            "Approved by Ada Lovelace on 2026-01-31",
            "Dropped: no longer needed",
        ] {
            let messages = requirement_messages(&REQUIREMENT.replace("Proposed", status));
            assert!(messages.is_empty(), "{status}: {messages:?}");
        }
    }

    #[test]
    fn rejects_missing_or_malformed_status() {
        let missing = requirement_messages(&REQUIREMENT.replace("## Status\n\nProposed\n\n", ""));
        assert_eq!(missing, ["REQ-0001 must contain a `## Status` section"]);
        for status in [
            "",
            "Approved",
            "Approved by Ada",
            "Approved by Ada on 2026-13-01",
            "Accepted by Ada on 2026-01-31",
            "Dropped:",
            "Proposed or approved",
        ] {
            let messages = requirement_messages(&REQUIREMENT.replace("Proposed", status));
            assert!(
                messages
                    .iter()
                    .any(|message| message.starts_with("status must be")),
                "{status}: {messages:?}"
            );
        }
    }

    #[test]
    fn adr_status_uses_accepted() {
        let fixture = Fixture::new();
        let path = fixture.root.join(".rdd/adrs/ADR-0001-test.md");
        let adr = |status: &str| {
            format!(
                "# ADR-0001: Test\n\n## Status\n\n{status}\n\n## Related\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n"
            )
        };
        fs::write(&path, adr("Accepted by Ada on 2026-01-31")).unwrap();
        assert!(validate(&fixture.root).unwrap().is_empty());
        fs::write(&path, adr("Approved by Ada on 2026-01-31")).unwrap();
        assert_eq!(validate(&fixture.root).unwrap().len(), 1);
    }

    #[test]
    fn superseded_must_link_to_the_same_artifact_type() {
        let wrong = requirement_messages(&REQUIREMENT.replace(
            "Proposed",
            "Superseded by [G-0001](../goals/G-0001-test-goal.md)",
        ));
        assert!(wrong[0].contains("another artifact of the same type"));

        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/goals/G-0002-old.md"),
            "# G-0002: Old\n\n## Status\n\nSuperseded by [G-0001](G-0001-test-goal.md)\n",
        )
        .unwrap();
        let mut index = fs::read_to_string(fixture.root.join(".rdd/README.md")).unwrap();
        index.push_str("[G-0002](goals/G-0002-old.md)\n");
        fs::write(fixture.root.join(".rdd/README.md"), index).unwrap();
        assert!(validate(&fixture.root).unwrap().is_empty());
    }

    #[test]
    fn retired_requirements_need_no_criteria_or_verification() {
        let messages = requirement_messages(
            "# REQ-0001: Old\n\n## Status\n\nDropped: not needed\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n",
        );
        assert!(messages.is_empty(), "{messages:?}");
    }

    #[test]
    fn approved_artifacts_cannot_have_open_questions() {
        let with_question = REQUIREMENT.replace(
            "## Verification",
            "## Open questions\n\n- Which users?\n\n## Verification",
        );
        assert!(requirement_messages(&with_question).is_empty());

        let approved = with_question.replace("Proposed", "Approved by Ada on 2026-01-31");
        assert_eq!(
            requirement_messages(&approved),
            ["an approved artifact must not have open questions"]
        );
        assert!(requirement_messages(&approved.replace("- Which users?", "None.")).is_empty());
    }

    #[test]
    fn requires_identified_unique_acceptance_criteria() {
        for (criteria, expected) in [
            ("", "at least one"),
            ("- It works", "must start with an ID"),
            ("- AC-1:", "must state an observable result"),
            ("- AC-1: One\n- AC-1: Two", "duplicate acceptance criterion"),
        ] {
            let messages = requirement_messages(&REQUIREMENT.replace("- AC-1: It works", criteria));
            assert!(
                messages.iter().any(|message| message.contains(expected)),
                "{criteria}: {messages:?}"
            );
        }
    }

    #[test]
    fn verification_is_recorded_per_criterion() {
        let two = REQUIREMENT.replace("- AC-1: It works", "- AC-1: It works\n- AC-2: It is fast");
        assert_eq!(
            requirement_messages(&two),
            ["AC-2 needs a record under `## Verification`"]
        );
        let partial = format!("{two}- AC-2: Unverified: no load test yet.\n");
        assert!(requirement_messages(&partial).is_empty());

        let conflicting = format!("{REQUIREMENT}- AC-1: Unverified: unsure.\n");
        assert!(requirement_messages(&conflicting)[0].contains("both verified and unverified"));
        let unknown = format!("{REQUIREMENT}- AC-7: Unverified: unsure.\n");
        assert!(requirement_messages(&unknown)[0].contains("unknown criterion AC-7"));
    }

    #[test]
    fn rejects_unusable_evidence() {
        let record = "Test `check` in [Evidence](../../tests/check.rs)";
        for (replacement, expected) in [
            (
                "[Evidence](../../tests/check.rs)",
                "must be `Test`, `Review`",
            ),
            ("Test `check`", "needs a relative link"),
            (
                "Test in [Evidence](../../tests/check.rs)",
                "name the test in backticks",
            ),
            (
                "Test `absent` in [Evidence](../../tests/check.rs)",
                "does not appear",
            ),
            ("Test `check` in [Evidence](../../tests)", "non-empty file"),
            (
                "Test `check` in [Evidence](../../tests/empty.rs)",
                "non-empty file",
            ),
            (
                "Test `check` in [G-0001](../goals/G-0001-test-goal.md)",
                "cannot be evidence",
            ),
            (
                "Review in [Evidence](../../tests/check.rs)",
                "review evidence must end",
            ),
            (
                "Review in [Evidence](../../tests/check.rs) on 2026-01-31",
                "review evidence must end",
            ),
        ] {
            let messages = requirement_messages(&REQUIREMENT.replace(record, replacement));
            assert!(
                messages.iter().any(|message| message.contains(expected)),
                "{replacement}: {messages:?}"
            );
        }
    }

    #[test]
    fn accepts_a_dated_review_of_a_revision() {
        let messages = requirement_messages(&REQUIREMENT.replace(
            "Test `check` in [Evidence](../../tests/check.rs)",
            "Review in [Evidence](../../tests/check.rs) on 2026-01-31 at `4f2a91c`",
        ));
        assert!(messages.is_empty(), "{messages:?}");
    }

    #[test]
    fn requires_adrs_to_link_to_a_goal_or_requirement() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/adrs/ADR-0001-test.md"),
            "# ADR-0001: Test\n\n## Status\n\nProposed\n",
        )
        .unwrap();

        let diagnostics = validate(&fixture.root).unwrap();
        assert!(
            diagnostics[0]
                .message
                .contains("at least one goal or requirement")
        );
    }

    #[test]
    fn ignores_fake_artifact_headings_in_code_blocks() {
        let fixture = Fixture::new();
        fs::write(
            fixture.root.join(".rdd/goals/G-0001-test-goal.md"),
            "```markdown\n# G-9999: Example only\n```\n\n# G-0001: Test goal\n\n## Status\n\nProposed\n\n## Related\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n",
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
