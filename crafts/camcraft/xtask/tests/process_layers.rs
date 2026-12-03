//! Provenance: our own process law (AGENTS.md **Process layers** and **Process files**, #5359).
//! The rules of AGENTS.md live in the core file and its layers under docs/process/. These pins keep
//! each bold rule name that a skill or an agent file cites findable, keep the rule names unique,
//! keep the process-file list of AGENTS.md and of xtask the same, and keep each skill pointed at
//! the layer of its task.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// The process files (AGENTS.md **Process files**). A directory ends with `/`.
const PROCESS_FILES: &[&str] = &[
    "AGENTS.md",
    "docs/process/",
    ".claude/agents/",
    ".claude/skills/",
    ".claude/PROCESS_VERSION",
    "xtask/",
    ".cargo/config.toml",
    "scripts/gate.ps1",
    "scripts/gate.sh",
    "scripts/release.ps1",
    "scripts/collect-decisions.ps1",
    "scripts/collect-decisions.sh",
    "crates/ui/AGENTS.md",
];

/// The layer files of AGENTS.md (AGENTS.md **Process layers**).
const LAYERS: &[&str] = &["issues", "pull-requests", "review", "merge", "code", "testing", "release", "roles"];

/// Each skill or agent file that does a task, and the layers that it tells the agent to read first.
const READ_FIRST: &[(&str, &[&str])] = &[
    (".claude/skills/agent-startup/SKILL.md", &["roles"]),
    (".claude/skills/camcraft-mcp/SKILL.md", &["code"]),
    (".claude/skills/classify-effort/SKILL.md", &["issues"]),
    (".claude/skills/fork-sync/SKILL.md", &["issues"]),
    (".claude/skills/gate/SKILL.md", &["testing"]),
    (".claude/skills/gh-issues/SKILL.md", &["issues"]),
    (".claude/skills/issue-claims/SKILL.md", &["issues"]),
    (".claude/skills/merge-ready/SKILL.md", &["merge", "review"]),
    (".claude/skills/release-cut/SKILL.md", &["release"]),
    (".claude/skills/repro-first/SKILL.md", &["testing"]),
    (".claude/skills/resolve-conflicts/SKILL.md", &["merge"]),
    (".claude/skills/review-prs/SKILL.md", &["review", "pull-requests"]),
    (".claude/skills/runners/SKILL.md", &["testing"]),
    (".claude/skills/second-session/SKILL.md", &["roles"]),
    (".claude/skills/start-orchestrator/SKILL.md", &["roles"]),
    (".claude/skills/takeover/SKILL.md", &["merge", "pull-requests"]),
    (".claude/skills/work-issue/SKILL.md", &["issues", "pull-requests", "code", "testing"]),
    (".claude/agents/coordinator.md", &["issues", "merge"]),
    (".claude/agents/gate-runner.md", &["testing"]),
    (".claude/agents/graph-updater.md", &["code"]),
    (".claude/agents/issue-worker.md", &["issues", "pull-requests", "code", "testing"]),
    (".claude/agents/PR-reviewer.md", &["review", "pull-requests"]),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("workspace root").to_path_buf()
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn norm(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The core and each layer, as (path, text).
fn law_files() -> Vec<(String, String)> {
    let mut out = vec![("AGENTS.md".to_string(), read("AGENTS.md"))];
    for layer in LAYERS {
        let rel = format!("docs/process/{layer}.md");
        out.push((rel.clone(), read(&rel)));
    }
    out
}

fn bold_names(text: &str) -> BTreeSet<String> {
    let bold = regex::Regex::new(r"\*\*([^*]+)\*\*").expect("regex");
    bold.captures_iter(&norm(text)).map(|c| clean(&c[1])).collect()
}

fn clean(name: &str) -> String {
    name.trim().trim_end_matches(['.', ':']).trim().to_string()
}

/// The markdown files of the skills (with their references) and of the agents.
fn cite_files() -> Vec<String> {
    let mut out = Vec::new();
    for dir in [".claude/skills", ".claude/agents"] {
        let mut stack = vec![root().join(dir)];
        while let Some(d) = stack.pop() {
            for entry in fs::read_dir(&d).unwrap_or_else(|e| panic!("list {}: {e}", d.display())) {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "md") {
                    let rel = path.strip_prefix(root()).expect("under root");
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    out.sort();
    out
}

/// The bold names that follow `AGENTS.md` in a citation: `AGENTS.md **A**, **B** and "C"`.
fn cited_names(text: &str) -> Vec<String> {
    let cite = regex::Regex::new(
        r#"AGENTS\.md\s*((?:(?:\*\*[^*]+\*\*|"[^"]*")\s*(?:\([^)]*\))?\s*(?:,|and|or)?\s*)+)"#,
    )
    .expect("regex");
    let bold = regex::Regex::new(r"\*\*([^*]+)\*\*").expect("regex");
    let text = norm(text);
    cite.captures_iter(&text)
        .flat_map(|c| bold.captures_iter(&c[1]).map(|b| clean(&b[1])).collect::<Vec<_>>())
        .collect()
}

#[test]
fn each_cited_rule_name_exists_in_the_core_or_a_layer() {
    let mut defined = BTreeSet::new();
    for (_, text) in law_files() {
        defined.extend(bold_names(&text));
    }
    let mut missing = BTreeMap::<String, Vec<String>>::new();
    let mut count = 0;
    for file in cite_files() {
        for name in cited_names(&read(&file)) {
            count += 1;
            if !defined.contains(&name) {
                missing.entry(name).or_default().push(file.clone());
            }
        }
    }
    assert!(count >= 50, "the citation scan found only {count} citations: the pattern is broken");
    assert!(missing.is_empty(), "rule names cited but not in AGENTS.md or docs/process/: {missing:#?}");
}

#[test]
fn each_rule_name_is_defined_once() {
    let start = regex::Regex::new(r"^\s*- \*\*([^*]+)\*\*").expect("regex");
    let mut seen = BTreeMap::<String, Vec<String>>::new();
    for (path, text) in law_files() {
        for line in text.lines() {
            if let Some(c) = start.captures(line) {
                seen.entry(clean(&c[1])).or_default().push(path.clone());
            }
        }
    }
    let twice: Vec<_> = seen.iter().filter(|(_, v)| v.len() > 1).collect();
    assert!(seen.len() >= 100, "found only {} rule names", seen.len());
    assert!(twice.is_empty(), "rule names defined more than once: {twice:#?}");
}

#[test]
fn the_process_file_list_of_agents_md_matches_xtask() {
    let law = read("AGENTS.md");
    let rule = law.split("- **Process files** are:").nth(1).expect("AGENTS.md **Process files**");
    let rule = rule.split("\n\n").next().expect("rule end");
    let tick = regex::Regex::new(r"`([^`]+)`").expect("regex");
    let listed: Vec<_> = tick.captures_iter(rule).map(|c| c[1].to_string()).collect();
    assert_eq!(listed, PROCESS_FILES, "AGENTS.md **Process files** and xtask PROCESS_FILES differ");
    for path in PROCESS_FILES {
        assert!(root().join(path.trim_end_matches('/')).exists(), "process file {path} does not exist");
    }
}

#[test]
fn the_core_indexes_each_layer_and_each_layer_says_so() {
    let core = read("AGENTS.md");
    let lines = core.lines().count();
    assert!((300..=470).contains(&lines), "the core AGENTS.md has {lines} lines, not about 300-450");
    let index = core.split("## Process layers").nth(1).expect("the index of the layers");
    for layer in LAYERS {
        let rel = format!("docs/process/{layer}.md");
        assert!(index.contains(&format!("`{rel}`")), "the index does not name {rel}");
        assert!(read(&rel).contains("This file is a layer of `AGENTS.md` (**Process layers**)"), "{rel} has no layer note");
    }
}

#[test]
fn each_task_file_names_its_layer_first() {
    for (file, layers) in READ_FIRST {
        let text = read(file);
        let line = text
            .lines()
            .find(|l| l.starts_with("Read first: "))
            .unwrap_or_else(|| panic!("{file} has no `Read first:` line"));
        assert!(line.contains("**Process layers**"), "{file}: the line cites no rule");
        for layer in *layers {
            let rel = format!("`docs/process/{layer}.md`");
            assert!(line.contains(&rel), "{file} does not name {rel} first");
        }
        let head: String = text.lines().take(16).collect::<Vec<_>>().join("\n");
        assert!(head.contains("Read first: "), "{file}: the `Read first:` line is not in the first lines");
    }
}
