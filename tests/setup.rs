// RDD: REQ-0010
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const INSTALLED: &[&str] = &[
    ".rdd/MODEL.md",
    ".github/instructions/rdd.instructions.md",
    ".github/skills/rdd-semantic-check/SKILL.md",
];

struct Project(PathBuf);

impl Project {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rdd-setup-{name}-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn setup(&self) -> Output {
        Command::new("sh")
            .arg(repository().join("scripts/setup-rdd.sh"))
            .current_dir(&self.0)
            .output()
            .unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn messages(root: &Path) -> Vec<String> {
    rdd_checker::validate(root)
        .unwrap()
        .iter()
        .map(|diagnostic| diagnostic.display(root))
        .collect()
}

#[test]
fn setup_installs_a_valid_project_without_artifacts() {
    let project = Project::new("fresh");

    assert!(project.setup().status.success());

    assert_eq!(messages(&project.0), Vec::<String>::new());
    for directory in ["goals", "requirements", "adrs"] {
        let names: Vec<_> = fs::read_dir(project.0.join(".rdd").join(directory))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, [".gitkeep"], "{directory}");
    }
}

#[test]
fn setup_does_not_overwrite_existing_files() {
    let project = Project::new("existing");
    fs::write(project.0.join("AGENTS.md"), "mine\n").unwrap();

    let output = project.setup();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("AGENTS.md"));
    assert_eq!(
        fs::read_to_string(project.0.join("AGENTS.md")).unwrap(),
        "mine\n"
    );
    assert!(!project.0.join(".rdd").exists());
}

#[test]
fn installed_guidance_matches_this_repository() {
    for file in INSTALLED {
        assert_eq!(
            fs::read_to_string(repository().join(file)).unwrap(),
            fs::read_to_string(repository().join("templates/rdd").join(file)).unwrap(),
            "{file} differs from its copy under templates/rdd"
        );
    }
}

#[test]
fn tutorial_artifacts_are_valid() {
    let project = Project::new("tutorial");
    assert!(project.setup().status.success());
    let tutorial = fs::read_to_string(repository().join("docs/rdd-tutorial.md")).unwrap();
    let paths = [
        "goals/G-0001-reading-list.md",
        "requirements/REQ-0001-save-reading-item.md",
        "requirements/REQ-0002-private-list.md",
        "adrs/ADR-0001-store-reading-items.md",
    ];
    let examples: Vec<_> = tutorial
        .split("```markdown\n")
        .skip(1)
        .map(|rest| rest.split("```").next().unwrap())
        .collect();
    assert_eq!(examples.len(), paths.len());
    let mut index = String::new();
    for (path, example) in paths.iter().zip(examples) {
        assert!(tutorial.contains(path), "{path}");
        fs::write(project.0.join(".rdd").join(path), example).unwrap();
        index.push_str(&format!("- [artifact]({path})\n"));
    }
    fs::write(project.0.join(".rdd/README.md"), index).unwrap();

    assert_eq!(messages(&project.0), Vec::<String>::new());
}
