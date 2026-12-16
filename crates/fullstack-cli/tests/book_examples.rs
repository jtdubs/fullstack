//! Verifies every ```fscalc fenced code block in `book/src/**/*.md` against `fullstack-core`.
//!
//! Supported fence tags:
//! - ```` ```fscalc ```` — default radians mode
//! - ```` ```fscalc,deg ```` — degrees angle mode
//! - ```` ```fscalc,grad ```` — gradians angle mode
//! - ```` ```fscalc,ignore ```` — skip execution (e.g. non-deterministic examples)
//!
//! Supported assertion comments inside a block:
//! - `# => <expected>` — asserts formatted top-of-stack equals `<expected>`
//! - `# !> <substring>` — asserts the immediately preceding expression line fails with an
//!   error message containing `<substring>` (case-insensitive)

use std::fs;
use std::path::{Path, PathBuf};

use fullstack_core::{AngleMode, Calculator, FormatOptions, Value};

fn format_value(calc: &Calculator, val: &Value) -> String {
    match calc.format_value(val) {
        (num, Some(unit)) if num.is_empty() => unit,
        (num, Some(unit)) => format!("{num} {unit}"),
        (num, None) => num,
    }
}

fn collect_markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", dir.display()))
        .map(|entry| entry.expect("failed to read dir entry").path())
        .collect();
    entries.sort();

    for path in entries {
        if path.is_dir() {
            collect_markdown_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("md") {
            out.push(path);
        }
    }
}

struct FscalcBlock {
    file: PathBuf,
    start_line: usize,
    angle_mode: AngleMode,
    lines: Vec<(usize, String)>,
}

fn parse_blocks(file: &Path) -> Vec<FscalcBlock> {
    let content = fs::read_to_string(file)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", file.display()));
    let mut blocks = Vec::new();
    let mut current: Option<FscalcBlock> = None;

    for (idx, raw_line) in content.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();

        if let Some(block) = current.as_mut() {
            if trimmed == "```" {
                blocks.push(current.take().expect("block present"));
            } else {
                block.lines.push((line_no, raw_line.to_string()));
            }
            continue;
        }

        if let Some(info) = trimmed.strip_prefix("```") {
            let tags: Vec<&str> = info.trim().split(',').map(str::trim).collect();
            if tags.first() == Some(&"fscalc") {
                if tags.contains(&"ignore") {
                    continue;
                }
                let angle_mode = if tags.contains(&"deg") {
                    AngleMode::Degrees
                } else if tags.contains(&"grad") {
                    AngleMode::Gradians
                } else {
                    AngleMode::Radians
                };
                current = Some(FscalcBlock {
                    file: file.to_path_buf(),
                    start_line: line_no,
                    angle_mode,
                    lines: Vec::new(),
                });
            }
        }
    }

    assert!(
        current.is_none(),
        "{}: unclosed ```fscalc fence starting at line {}",
        file.display(),
        current.unwrap().start_line
    );

    blocks
}

fn run_block(block: &FscalcBlock) -> usize {
    let mut calc = Calculator::with_defaults(FormatOptions::default(), block.angle_mode);
    let mut assertions = 0usize;
    let mut i = 0usize;

    while i < block.lines.len() {
        let (line_no, ref raw) = block.lines[i];
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        if let Some(expected) = trimmed.strip_prefix("# =>") {
            let expected = expected.trim();
            let top = calc.top().unwrap_or_else(|| {
                panic!(
                    "{}:{}: expected top-of-stack '{expected}', but stack is empty",
                    block.file.display(),
                    line_no
                )
            });
            let actual = format_value(&calc, top);
            assert_eq!(
                actual,
                expected,
                "{}:{}: output mismatch (block starting at line {})",
                block.file.display(),
                line_no,
                block.start_line
            );
            assertions += 1;
            i += 1;
            continue;
        }

        if trimmed.starts_with("# !>") {
            panic!(
                "{}:{}: unexpected '# !>' without a preceding expression line",
                block.file.display(),
                line_no
            );
        }

        if trimmed.starts_with('#') {
            i += 1;
            continue;
        }

        // Look ahead for an error expectation `# !> <substring>` on the next non-blank line.
        let mut next_idx = i + 1;
        while next_idx < block.lines.len() && block.lines[next_idx].1.trim().is_empty() {
            next_idx += 1;
        }
        let expected_err = if next_idx < block.lines.len() {
            block.lines[next_idx]
                .1
                .trim()
                .strip_prefix("# !>")
                .map(str::trim)
        } else {
            None
        };

        match (calc.eval_line(trimmed), expected_err) {
            (Ok(()), None) => {
                i += 1;
            }
            (Ok(()), Some(substr)) => {
                panic!(
                    "{}:{}: expected error containing '{substr}' for `{trimmed}`, but evaluation succeeded",
                    block.file.display(),
                    line_no
                );
            }
            (Err(err), Some(substr)) => {
                let msg = err.to_string();
                assert!(
                    msg.to_lowercase().contains(&substr.to_lowercase()),
                    "{}:{}: error '{msg}' did not contain expected substring '{substr}'",
                    block.file.display(),
                    line_no
                );
                assertions += 1;
                i = next_idx + 1;
            }
            (Err(err), None) => {
                panic!(
                    "{}:{}: unexpected evaluation error for `{trimmed}`: {err}",
                    block.file.display(),
                    line_no
                );
            }
        }
    }

    assertions
}

#[test]
fn all_mdbook_fscalc_examples_pass() {
    let book_src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("book")
        .join("src");
    assert!(
        book_src.is_dir(),
        "book/src directory not found at {}",
        book_src.display()
    );

    let mut files = Vec::new();
    collect_markdown_files(&book_src, &mut files);
    assert!(!files.is_empty(), "no markdown files found in book/src");

    let mut total_blocks = 0usize;
    let mut total_assertions = 0usize;

    for file in &files {
        let blocks = parse_blocks(file);
        for block in &blocks {
            total_blocks += 1;
            total_assertions += run_block(block);
        }
    }

    assert!(
        total_blocks >= 20,
        "expected at least 20 fscalc blocks in book/src, found {total_blocks}"
    );
    assert!(
        total_assertions >= 40,
        "expected at least 40 assertions in book/src, found {total_assertions}"
    );
}
