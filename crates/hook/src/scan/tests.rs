use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::{ChildRunner, EnvConfig, Services};
use serde_json::{Value, json};

use super::{ENV_IGNORE, ENV_LOG, run};
use crate::testing::{Sandbox, Steps};
use crate::{ENV_GATE, Output};

const LONG_COMMENT: &str = "# one\n# two\n# three\nx = 1\n";
const WRITE: &str = "cat > a.py <<EOF";
const STOP_CLOSING: &str = "Fix these before you end the turn.";

// A repository on main with one clean Python file, a branch that has no change yet, and an
// environment whose temporary folder, home and log are the sandbox's own.
struct Scene {
    sandbox: Sandbox,
    env: EnvConfig,
    services: Services,
}

impl Scene {
    fn new() -> Self {
        Self::with(&[])
    }

    fn with(extra: &[(&str, String)]) -> Self {
        Self::built(extra, true)
    }

    // A repository that has no commit, so that no revision resolves.
    fn unborn() -> Self {
        Self::built(&[], false)
    }

    fn built(extra: &[(&str, String)], committed: bool) -> Self {
        let sandbox = Sandbox::new();
        sandbox.mkdir("repo");
        sandbox.mkdir("tmp");
        sandbox.git(&["init", "--quiet", "-b", "main"]);
        sandbox.put("repo/a.py", "x = 0\n");
        if committed {
            sandbox.git(&["add", "-A"]);
            sandbox.git(&["commit", "--quiet", "-m", "fixture"]);
            sandbox.git(&["checkout", "--quiet", "-b", "work"]);
        }
        let mut vars: Vec<(&str, OsString)> = vec![
            (
                "GIT_CEILING_DIRECTORIES",
                sandbox.path().as_os_str().to_owned(),
            ),
            ("TMPDIR", sandbox.path().join("tmp").into_os_string()),
            (ENV_LOG, sandbox.path().join("scan.jsonl").into_os_string()),
        ];
        vars.extend(
            extra
                .iter()
                .map(|(name, value)| (*name, OsString::from(value))),
        );
        let env = sandbox.env(&vars);
        let services = Services::new(&env);
        Self {
            sandbox,
            env,
            services,
        }
    }

    fn call(&self, payload: &Value) -> Output {
        let text = payload.to_string();
        let mut stdin = text.as_bytes();
        run(&self.env, &self.services, &mut stdin, &Steps::fixed())
    }

    fn post(&self, command: &str) -> Output {
        self.call(&json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s1",
            "cwd": self.sandbox.root(),
            "tool_input": {"command": command},
        }))
    }

    fn stop(&self, event: &str, active: bool) -> Output {
        self.call(&json!({
            "hook_event_name": event,
            "session_id": "s1",
            "cwd": self.sandbox.root(),
            "stop_hook_active": active,
        }))
    }

    fn write(&self, text: &str) {
        self.sandbox.put("repo/a.py", text);
    }

    // The absolute path that a report names, from the repository root that git resolves.
    fn shown(&self, relative: &str) -> String {
        let repo = fs::canonicalize(self.sandbox.path().join("repo")).expect("the repo resolves");
        repo.join(relative).to_string_lossy().into_owned()
    }

    fn records(&self) -> Vec<Value> {
        let path = self.sandbox.path().join("scan.jsonl");
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
            Err(error) => panic!("the scan log does not read: {error}"),
        };
        text.lines()
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect()
    }

    fn reasons(&self) -> Vec<String> {
        let records = self.records();
        let reasons = records.iter().map(|record| record["reason"].as_str());
        reasons
            .map(|reason| reason.expect("a reason").to_owned())
            .collect()
    }
}

// No edit was blocked, so the text names the write, asks for an edit, and never for a retry.
#[test]
fn a_shell_write_that_adds_a_long_comment_exits_2_with_the_scan_layout() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);

    let output = scene.post(WRITE);

    assert_eq!(output.code, 2);
    assert_eq!(output.stdout, "");
    assert_eq!(
        output.stderr,
        format!(
            "Erosion gate findings after this shell write:\n\
             {}:1: 3-line comment; why-comments run 1-2 lines\n\
             - No banner comments. Why-comments run 1-2 lines.\n\
             Edit each flagged file to delete the flagged text. Do not reword it.\n\
             This write skipped the Write/Edit gate. Fix these now.\n",
            scene.shown("a.py")
        )
    );
}

// The real check gives the rule names that pick the rule lines.
#[test]
fn a_private_docstring_prints_the_docstring_lines_and_no_other_rule_line() {
    let scene = Scene::new();
    scene.write("def _f():\n    \"\"\"Doc.\"\"\"\n");

    let output = scene.post(WRITE);

    let lines: Vec<&str> = output.stderr.lines().collect();
    let finding = format!(
        "{}:1: docstring on non-public function _f",
        scene.shown("a.py")
    );
    assert_eq!(
        lines[1..4],
        [
            finding.as_str(),
            "- Docstrings on public API only; none on _private or dunder functions, Rust items \
             without pub, or trait impls.",
            "- No Args/Returns/Raises sections, JSDoc @param/@returns tags or Rust # Arguments/# \
             Returns sections; the typed signature carries them.",
        ],
        "{}",
        output.stderr
    );
    assert_eq!(lines.len(), 6, "{}", output.stderr);
}

#[test]
fn a_suppression_prints_the_suppression_line_and_no_other_rule_line() {
    let scene = Scene::new();
    scene.write("x = 1  # noqa\n");

    let output = scene.post(WRITE);

    assert_eq!(
        output.stderr,
        format!(
            "Erosion gate findings after this shell write:\n\
             {}:1: lint suppression: # noqa\n\
             - Never silence a linter, formatter or type checker; fix the code it flags.\n\
             Edit each flagged file to delete the flagged text. Do not reword it.\n\
             This write skipped the Write/Edit gate. Fix these now.\n",
            scene.shown("a.py")
        )
    );
}

#[test]
fn the_same_finding_is_reported_once_after_a_write() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);

    let first = scene.post(WRITE);
    let again = scene.post(WRITE);

    assert_eq!(first.code, 2);
    assert_eq!(again, Output::default());
    assert_eq!(scene.reasons(), ["reported", "clean"]);
}

#[test]
fn a_later_write_that_changes_the_file_reports_its_old_finding_with_the_new_one() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);
    scene.post(WRITE);
    scene.write("# one\n# two\n# three\nx = 1\n# four\n# five\n# six\ny = 2\n");

    let output = scene.post(WRITE);

    assert_eq!(output.code, 2);
    assert_eq!(
        output.stderr.matches("-line comment").count(),
        2,
        "{}",
        output.stderr
    );
    assert!(output.stderr.contains("repo/a.py:1:"), "{}", output.stderr);
    assert!(output.stderr.contains("repo/a.py:5:"), "{}", output.stderr);
}

#[test]
fn a_write_to_another_file_does_not_report_a_finding_again() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);
    scene.post(WRITE);
    scene.sandbox.put("repo/b.py", "y = 2\n");

    let output = scene.post("cat > b.py <<EOF");

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["reported", "clean"]);
}

#[test]
fn a_stop_after_a_write_reports_every_finding_still_on_disk_even_one_already_reported() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);
    scene.post(WRITE);

    let stopped = scene.stop("Stop", false);
    let again = scene.stop("SubagentStop", false);

    assert_eq!(stopped.code, 2);
    assert_eq!(
        stopped.stderr.lines().next(),
        Some("Erosion gate findings before this stop:")
    );
    assert_eq!(stopped.stderr.lines().last(), Some(STOP_CLOSING));
    assert!(stopped.stderr.contains("repo/a.py:1: 3-line comment"));
    assert_eq!(again, stopped);
}

#[test]
fn a_stop_with_stop_hook_active_exits_0_and_scans_nothing() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);
    scene.post(WRITE);

    let output = scene.stop("Stop", true);

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["reported", "stop_hook_active"]);
}

#[test]
fn a_stop_ends_clean_once_the_text_is_fixed() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);
    scene.post(WRITE);
    scene.write("# one\nx = 1\n");

    let output = scene.stop("Stop", false);

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["reported", "clean"]);
}

#[test]
fn a_stop_scans_only_the_roots_that_a_shell_write_marked() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);

    let output = scene.stop("Stop", false);

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["no_roots"]);
}

#[test]
fn a_command_that_does_not_write_is_not_scanned() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);

    let output = scene.post("git status && cat a.py");

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["not_a_write"]);
    assert_eq!(scene.stop("Stop", false), Output::default());
}

#[test]
fn a_finding_that_the_base_already_holds_is_not_reported() {
    let scene = Scene::new();
    scene.sandbox.git(&["checkout", "--quiet", "main"]);
    scene.write(LONG_COMMENT);
    scene
        .sandbox
        .git(&["commit", "--quiet", "-am", "inherited"]);
    scene.sandbox.git(&["checkout", "--quiet", "-b", "later"]);
    scene.write("# one\n# two\n# three\nx = 2\n");

    let output = scene.post(WRITE);

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["clean"]);
}

#[test]
fn a_repository_that_sets_the_check_to_advisory_is_not_scanned() {
    let scene = Scene::new();
    scene.sandbox.put(
        "repo/.agentless-mcp.json",
        r#"{"erosion_gate": {"comment_delta": "advisory"}}"#,
    );
    scene.write(LONG_COMMENT);

    let output = scene.post(WRITE);

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["clean"]);
}

#[test]
fn the_environment_mode_off_turns_the_hook_off_with_no_record() {
    let scene = Scene::with(&[(ENV_GATE, "off".to_owned())]);
    scene.write(LONG_COMMENT);

    assert_eq!(scene.post(WRITE), Output::default());
    assert_eq!(scene.stop("Stop", false), Output::default());
    assert_eq!(scene.records(), Vec::<Value>::new());
}

#[test]
fn an_ignored_root_is_neither_marked_nor_scanned() {
    let scene = Scene::new();
    let root = io::resolve(&scene.sandbox.root()).expect("a resolved root");
    let env = scene.sandbox.env(&[
        (
            "GIT_CEILING_DIRECTORIES",
            scene.sandbox.path().as_os_str().to_owned(),
        ),
        ("TMPDIR", scene.sandbox.path().join("tmp").into_os_string()),
        (
            ENV_LOG,
            scene.sandbox.path().join("scan.jsonl").into_os_string(),
        ),
        (ENV_IGNORE, root.into_os_string()),
    ]);
    let services = Services::new(&env);
    scene.write(LONG_COMMENT);
    let payload = json!({
        "hook_event_name": "PostToolUse",
        "session_id": "s1",
        "cwd": scene.sandbox.root(),
        "tool_input": {"command": WRITE},
    })
    .to_string();

    let output = run(&env, &services, &mut payload.as_bytes(), &Steps::fixed());

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["no_roots"]);
}

#[test]
fn a_payload_with_a_missing_field_exits_0_and_is_logged() {
    let scene = Scene::new();

    let output = scene.call(&json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": "/w"}));

    assert_eq!(output, Output::default());
    assert_eq!(
        scene.reasons(),
        ["malformed payload: payload.stop_hook_active is missing"]
    );
    assert_eq!(scene.records()[0]["event"], Value::Null);
}

#[test]
fn a_record_names_the_event_the_session_and_the_counts() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);

    scene.post(WRITE);

    let records = scene.records();
    let [record] = records.as_slice() else {
        panic!("one record: {records:?}");
    };
    assert_eq!(record["hook"], "erosion-scan");
    assert_eq!(record["event"], "PostToolUse");
    assert_eq!(record["session_id"], "s1");
    assert_eq!(record["roots"], 1);
    assert_eq!(record["findings"], 1);
    assert_eq!(record["error"], Value::Null);
}

#[test]
fn more_than_fifteen_findings_list_fifteen_and_count_the_rest() {
    let scene = Scene::new();
    let blocks: Vec<String> = (0..17)
        .map(|index| format!("# a{index}\n# b{index}\n# c{index}\nx{index} = 1\n"))
        .collect();
    let text = blocks.concat();
    scene.write(&text);

    let output = scene.post(WRITE);

    assert_eq!(output.code, 2);
    assert_eq!(output.stderr.matches("-line comment").count(), 15);
    assert!(output.stderr.contains("...and 2 more findings"));
}

#[test]
fn the_state_lives_below_the_temporary_folder() {
    let scene = Scene::new();
    scene.write(LONG_COMMENT);
    scene.post(WRITE);

    let state: PathBuf = scene.sandbox.path().join("tmp").join("agentless_scan");
    assert!(state.is_dir());
}

#[test]
fn a_root_that_cannot_be_scanned_is_logged_as_degraded_and_exits_0() {
    let scene = Scene::unborn();
    scene.write(LONG_COMMENT);

    let output = scene.post(WRITE);

    assert_eq!(output, Output::default());
    assert_eq!(scene.reasons(), ["degraded"]);
    let error = scene.records()[0]["error"]
        .as_str()
        .expect("an error")
        .to_owned();
    assert!(
        error.contains("--since HEAD does not name a commit"),
        "{error}"
    );
}

// A stand-in for ruff that counts its runs and prints no finding, so no test starts a process.
#[derive(Default)]
struct CountingLinter {
    runs: AtomicUsize,
}

impl ChildRunner for CountingLinter {
    fn run(&self, _: &io::Spec) -> io::Outcome {
        self.runs.fetch_add(1, Ordering::Relaxed);
        io::Outcome::Exited {
            status: ExitStatus::from_raw(0),
            stdout: b"[]".to_vec(),
            stderr: Vec::new(),
        }
    }
}

// A shell write of a long comment in a repository with a ruff config and `config`, and the number
// of linter runs that the scan started.
fn linted_write(config: &str) -> (Output, usize) {
    let mut scene = Scene::new();
    let linter = Arc::new(CountingLinter::default());
    scene.services.runner = Arc::clone(&linter) as Arc<dyn ChildRunner>;
    scene.sandbox.put("repo/ruff.toml", "line-length = 100\n");
    scene.sandbox.put("repo/.agentless-mcp.json", config);
    scene.write(LONG_COMMENT);
    let output = scene.post(WRITE);
    (output, linter.runs.load(Ordering::Relaxed))
}

#[test]
fn the_built_in_modes_scan_comment_delta_and_never_start_the_linter() {
    let (output, runs) = linted_write("{}");

    assert_eq!(output.code, 2);
    assert!(
        output.stderr.contains("repo/a.py:1: 3-line comment"),
        "{}",
        output.stderr
    );
    assert_eq!(runs, 0);
}

#[test]
fn linter_delta_in_block_mode_lints_the_old_and_the_new_text() {
    let (output, runs) = linted_write(r#"{"erosion_gate": {"linter_delta": "block"}}"#);

    assert_eq!(output.code, 2);
    assert_eq!(runs, 2);
}

// 300 deleted files come before the new file in path order.
#[test]
fn deleted_files_take_no_place_under_the_file_limit() {
    let scene = Scene::new();
    let names: Vec<String> = (0..300).map(|index| format!("a{index:03}.py")).collect();
    for name in &names {
        scene.sandbox.put(&format!("repo/{name}"), "x = 0\n");
    }
    scene.sandbox.git(&["add", "-A"]);
    scene.sandbox.git(&["commit", "--quiet", "-m", "many"]);
    scene.sandbox.git(&["branch", "--quiet", "-f", "main"]);
    for name in &names {
        let removed = io::remove_file(&scene.sandbox.root().join(name)).expect("a committed file");
        assert!(removed, "{name} was not on disk");
    }
    scene.sandbox.git(&["add", "-A"]);
    scene.sandbox.git(&["commit", "--quiet", "-m", "deleted"]);
    scene.sandbox.put("repo/z.py", LONG_COMMENT);

    let written = scene.post(WRITE);
    let stopped = scene.stop("Stop", false);

    for output in [&written, &stopped] {
        assert_eq!(output.code, 2, "{}", output.stderr);
        assert!(
            output.stderr.contains("repo/z.py:1: 3-line comment"),
            "{}",
            output.stderr
        );
        assert!(
            !output.stderr.contains("did not check"),
            "{}",
            output.stderr
        );
    }
    assert_eq!(scene.reasons(), ["reported", "reported"]);
    assert_eq!(scene.records()[0]["unchecked"], 0);
}

#[test]
fn a_branch_over_the_file_limit_is_degraded_and_a_report_counts_the_files_left_out() {
    let scene = Scene::new();
    for index in 0..301 {
        scene
            .sandbox
            .put(&format!("repo/m{index:03}.py"), "x = 1\n");
    }

    let clean = scene.post(WRITE);
    scene.sandbox.put("repo/m000.py", LONG_COMMENT);
    let reported = scene.post(WRITE);

    assert_eq!(clean, Output::default());
    assert_eq!(scene.reasons(), ["degraded", "reported"]);
    assert_eq!(scene.records()[0]["unchecked"], 1);
    assert_eq!(reported.code, 2, "{}", reported.stderr);
    let lines: Vec<&str> = reported.stderr.lines().collect();
    let finding = format!(
        "{}:1: 3-line comment; why-comments run 1-2 lines",
        scene.shown("m000.py")
    );
    assert_eq!(
        lines[1..3],
        [
            finding.as_str(),
            "The scan did not check 1 changed file: it compares at most 300 changed files in each \
             repository.",
        ],
        "{}",
        reported.stderr
    );
}

// git hashes a stat-dirty file through its clean filter, so the scan never runs git diff there.
#[test]
fn a_root_whose_git_config_sets_a_clean_filter_is_skipped_and_the_filter_never_runs() {
    let scene = Scene::new();
    let ran = scene.sandbox.path().join("filter-ran");
    scene
        .sandbox
        .put("repo/.git/info/attributes", "*.py filter=probe\n");
    let filter = format!("touch '{}'; cat", ran.display());
    scene
        .sandbox
        .git(&["config", "filter.probe.clean", &filter]);
    scene.write(LONG_COMMENT);

    let output = scene.post(WRITE);

    assert_eq!(output, Output::default());
    assert!(!ran.exists(), "the scan ran the clean filter");
    assert_eq!(scene.reasons(), ["degraded"]);
    let skipped = scene.records()[0]["skipped"]
        .as_str()
        .expect("a skip note")
        .to_owned();
    assert!(
        skipped.ends_with(
            "/repo: skipped: its git config sets filter.probe.clean, a program that git diff can \
             run"
        ),
        "{skipped}"
    );
    scene.sandbox.git(&["diff", "--raw", "HEAD"]);
    assert!(ran.exists(), "a git diff of this tree runs the filter");
}

// A plain git diff checks a submodule's work tree under the submodule's own config, which the
// skip above never reads.
#[test]
fn the_scan_never_runs_a_clean_filter_that_a_submodule_config_names() {
    let scene = Scene::new();
    let ran = scene.sandbox.path().join("filter-ran");
    let source = scene.sandbox.path().join("source");
    let origin = source.to_str().expect("a UTF-8 sandbox path");
    scene.sandbox.put("source/s.py", "x = 1\n");
    let in_source = |args: &[&str]| {
        let args: Vec<&str> = ["-C", origin].iter().chain(args).copied().collect();
        scene.sandbox.git(&args);
    };
    in_source(&["init", "--quiet", "-b", "main"]);
    in_source(&["add", "-A"]);
    in_source(&["commit", "--quiet", "-m", "fixture"]);
    let add = ["-c", "protocol.file.allow=always", "submodule", "add"];
    scene
        .sandbox
        .git(&[&add[..], &["--quiet", origin, "sub"]].concat());
    scene.sandbox.git(&["commit", "--quiet", "-m", "submodule"]);
    let submodule = scene.sandbox.root().join("sub");
    let inside = submodule.to_str().expect("a UTF-8 sandbox path");
    let filter = format!("touch '{}'; cat", ran.display());
    let config = ["-C", inside, "config", "filter.probe.clean", &filter];
    scene.sandbox.git(&config);
    scene.sandbox.put(
        "repo/.git/modules/sub/info/attributes",
        "*.py filter=probe\n",
    );
    scene.sandbox.put("repo/sub/s.py", "x = 2\n");
    scene.write(LONG_COMMENT);

    let output = scene.post(WRITE);

    assert_eq!(output.code, 2, "{}", output.stderr);
    assert!(output.stderr.contains("a.py:1"), "{}", output.stderr);
    assert!(!ran.exists(), "the scan ran the submodule's clean filter");
    assert_eq!(scene.reasons(), ["reported"]);
    scene.sandbox.git(&["diff", "--raw", "-M", "main", "--"]);
    assert!(ran.exists(), "a git diff of this tree runs the filter");
}

// The write lands in the repository of the `cd`, so the scan covers it now and at the Stop.
#[test]
fn a_write_after_a_cd_to_another_repository_scans_that_repository_now_and_at_the_stop() {
    let scene = Scene::new();
    let other = scene.sandbox.path().join("other");
    let place = other.to_str().expect("a UTF-8 sandbox path");
    scene.sandbox.put("other/b.py", "x = 0\n");
    scene
        .sandbox
        .git(&["-C", place, "init", "--quiet", "-b", "main"]);
    scene.sandbox.git(&["-C", place, "add", "-A"]);
    scene
        .sandbox
        .git(&["-C", place, "commit", "--quiet", "-m", "fixture"]);
    scene.sandbox.put("other/c.py", LONG_COMMENT);
    let command = format!("cd {place} && cat > c.py <<'EOF'\n{LONG_COMMENT}EOF");

    let written = scene.post(&command);
    let stopped = scene.stop("Stop", false);

    for output in [&written, &stopped] {
        assert_eq!(output.code, 2, "{}", output.stderr);
        assert!(
            output.stderr.contains("other/c.py:1: 3-line comment"),
            "{}",
            output.stderr
        );
    }
    assert_eq!(scene.records()[0]["roots"], 2);
}
