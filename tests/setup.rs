// RDD: REQ-0010
#![cfg(unix)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Files that this repository uses in the same form as it installs them.
const INSTALLED: &[&str] = &[
    ".rdd/MODEL.md",
    ".rdd/WORKFLOW.md",
    ".claude/skills/rdd-semantic-check/SKILL.md",
];

/// Revisions of the main branch whose setup script installed something different.
const EARLIER_VERSIONS: &[&str] = &["e17a42c", "54d0d37", "aa423dc"];

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct Project(PathBuf);

impl Project {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "rdd-setup-{name}-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn setup(&self) -> Output {
        self.run_setup(repository())
    }

    fn run_setup(&self, metamodel: &Path) -> Output {
        Command::new("sh")
            .arg(metamodel.join("scripts/setup-rdd.sh"))
            .current_dir(&self.0)
            .output()
            .unwrap()
    }

    /// Installs RDD the way an earlier revision did.
    fn setup_earlier(&self, revision: &str) {
        let earlier = Project::new(&format!("source-{revision}"));
        let script = format!(
            "git -C '{}' archive {revision} scripts templates | tar -x",
            repository().display()
        );
        let unpacked = Command::new("sh")
            .args(["-c", &script])
            .current_dir(&earlier.0)
            .status()
            .unwrap();
        assert!(
            unpacked.success() && earlier.0.join("scripts/setup-rdd.sh").exists(),
            "revision {revision} is missing; this test needs a full clone"
        );
        assert!(self.run_setup(&earlier.0).status.success());
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }

    fn write(&self, path: &str, contents: &str) {
        fs::write(self.0.join(path), contents).unwrap();
    }

    fn files(&self) -> BTreeMap<String, String> {
        let mut files = BTreeMap::new();
        let mut directories = vec![self.0.clone()];
        while let Some(directory) = directories.pop() {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    directories.push(path);
                } else {
                    let name = path.strip_prefix(&self.0).unwrap().display().to_string();
                    files.insert(name, fs::read_to_string(&path).unwrap());
                }
            }
        }
        files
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

fn template(path: &str) -> String {
    fs::read_to_string(repository().join("templates/rdd").join(path)).unwrap()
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
    // The files that AI assistants load by themselves.
    assert_eq!(project.read("AGENTS.md"), template("AGENTS.md"));
    assert!(project.read("CLAUDE.md").contains("\n@AGENTS.md\n"));

    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repository())
        .output()
        .unwrap();
    let revision = String::from_utf8(head.stdout).unwrap();
    assert!(
        project
            .read(".rdd/check.sh")
            .contains(&format!("\nrevision={revision}"))
    );
}

#[test]
fn setup_adds_to_existing_instructions() {
    let project = Project::new("existing");
    project.write("AGENTS.md", "# Mine\n\nUse tabs.\n");
    project.write("CLAUDE.md", "Be brief.\n");

    assert!(project.setup().status.success());

    let agents = project.read("AGENTS.md");
    assert!(agents.starts_with("# Mine\n\nUse tabs.\n"));
    assert!(agents.contains(&template("AGENTS.md")));
    let claude = project.read("CLAUDE.md");
    assert!(claude.starts_with("Be brief.\n"));
    assert!(claude.contains("\n@AGENTS.md\n"));
}

#[test]
fn setup_leaves_a_working_claude_file_alone() {
    let project = Project::new("claude");
    project.write("CLAUDE.md", "@AGENTS.md\nBe brief.\n");
    assert!(project.setup().status.success());
    assert_eq!(project.read("CLAUDE.md"), "@AGENTS.md\nBe brief.\n");

    let project = Project::new("claude-link");
    project.write("AGENTS.md", "Mine\n");
    std::os::unix::fs::symlink("AGENTS.md", project.0.join("CLAUDE.md")).unwrap();
    assert!(project.setup().status.success());
    assert_eq!(project.read("AGENTS.md").matches("rdd-begin").count(), 1);
    assert_eq!(project.read("CLAUDE.md"), project.read("AGENTS.md"));
}

#[test]
fn repeating_setup_changes_nothing() {
    let project = Project::new("repeat");
    project.write("AGENTS.md", "Mine\n");
    assert!(project.setup().status.success());
    let before = project.files();

    assert!(project.setup().status.success());

    assert_eq!(project.files(), before);
}

#[test]
fn setup_replaces_only_its_block() {
    let project = Project::new("block");
    project.write(
        "AGENTS.md",
        "Before\n<!-- rdd-begin: old -->\nOld rules\n<!-- rdd-end -->\nAfter\n",
    );

    assert!(project.setup().status.success());

    assert_eq!(
        project.read("AGENTS.md"),
        format!("Before\n{}After\n", template("AGENTS.md"))
    );
}

#[test]
fn setup_upgrades_earlier_versions() {
    for revision in EARLIER_VERSIONS {
        let project = Project::new(revision);
        project.setup_earlier(revision);
        let index = format!("{}\n- mine\n", project.read(".rdd/README.md"));
        project.write(".rdd/README.md", &index);
        project.write(".rdd/goals/G-0001-mine.md", "# G-0001: Mine\n");

        let output = project.setup();

        assert!(output.status.success(), "{revision}: {output:?}");
        assert_eq!(project.read(".rdd/README.md"), index);
        assert_eq!(
            project.read(".rdd/goals/G-0001-mine.md"),
            "# G-0001: Mine\n"
        );
        assert_eq!(project.read("AGENTS.md"), template("AGENTS.md"));
        assert_eq!(project.read(".rdd/MODEL.md"), template(".rdd/MODEL.md"));
        assert!(!project.0.join(".github/instructions").exists());
        assert!(!project.0.join(".github/skills/rdd-semantic-check").exists());
        assert!(
            !project
                .files()
                .keys()
                .any(|path| path.ends_with(".rdd-old"))
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("Replace its Conventions"));
    }
}

#[test]
fn upgrade_keeps_local_changes() {
    let project = Project::new("changed");
    project.setup_earlier(EARLIER_VERSIONS[0]);
    let retired = ".github/instructions/rdd.instructions.md";
    for file in [".rdd/templates/goal.md", retired, "AGENTS.md"] {
        project.write(file, &format!("{}\nMy rule\n", project.read(file)));
    }
    let goal = project.read(".rdd/templates/goal.md");

    let output = project.setup();

    assert!(output.status.success());
    assert_eq!(project.read(".rdd/templates/goal.md.rdd-old"), goal);
    assert!(project.read(retired).contains("My rule"));
    assert!(project.read("AGENTS.md").contains("My rule"));
    let report = String::from_utf8_lossy(&output.stdout).into_owned();
    for expected in [
        ".rdd/templates/goal.md had local changes",
        "rdd.instructions.md is no longer used",
        "AGENTS.md has older RDD guidance",
    ] {
        assert!(report.contains(expected), "{expected}: {report}");
    }

    let blocked = project.setup();
    assert!(!blocked.status.success());
    assert!(String::from_utf8_lossy(&blocked.stderr).contains("goal.md.rdd-old"));
}

#[test]
fn setup_refuses_to_write_outside_the_project() {
    let outside = Project::new("outside");
    let project = Project::new("linked");
    std::os::unix::fs::symlink(&outside.0, project.0.join(".rdd")).unwrap();

    let output = project.setup();

    assert!(!output.status.success());
    assert!(outside.files().is_empty());
    assert!(!project.0.join("AGENTS.md").exists());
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
    let agents = fs::read_to_string(repository().join("AGENTS.md")).unwrap();
    assert!(agents.contains(&template("AGENTS.md")));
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
