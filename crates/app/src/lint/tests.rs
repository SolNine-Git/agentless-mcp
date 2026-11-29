use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use git::Submodules;
use json::{JsonForm, to_text};
use serde::Deserialize;
use serde_json::Value;

use super::{BlockSource, LintForm, LintReport, LintRequest, RevisionLimits, lint, lint_with};
use crate::clock::PinnedClock;
use crate::pairs::Stored;
use crate::reuse::StoredUnits;
use crate::testing::{MANIFEST_DIR, Sandbox, buildable_cases};
use crate::{After, Error, FormKind, Noted, PairSelection, Repo, Tags};

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Expected {
    Report(String),
    Error((String, String)),
}

#[derive(Debug, Deserialize)]
struct Scenario {
    name: String,
    steps: Vec<Vec<Value>>,
    form: String,
    target: String,
    after: Option<BTreeMap<String, Value>>,
    checks: Vec<String>,
    root: Option<String>,
    cache: Option<String>,
    budget: Option<String>,
    expected: Expected,
}

fn shown(sandbox: &Sandbox, found: Noted<Result<LintReport, Error>>) -> Expected {
    let place = sandbox.path().display().to_string();
    assert_eq!(found.diagnostics, Vec::<String>::new());
    match found.value {
        Ok(report) => {
            let text = to_text(&report, JsonForm::Compact).expect("a report serializes");
            Expected::Report(text.replace(&place, "<SANDBOX>"))
        }
        Err(Error::Kind(kind)) => {
            let name = match &kind {
                kernel::Error::OperationFailed(_) => "OperationFailed",
                kernel::Error::RevisionUnresolved(_) => "RevisionUnresolved",
                other => panic!("an unexpected kind {other:?}"),
            };
            Expected::Error((
                name.to_owned(),
                kind.to_string().replace(&place, "<SANDBOX>"),
            ))
        }
        Err(other) => panic!("a defect: {other:?}"),
    }
}

// The proposed text: in memory as the hook passes it, or the file the CLI names.
fn after(sandbox: &Sandbox, spec: &BTreeMap<String, Value>, in_memory: bool) -> After {
    let text = match (spec.get("text"), spec.get("repeat"), spec.get("file")) {
        (Some(text), _, _) => text.as_str().expect("a text").to_owned(),
        (_, Some(Value::Array(repeat)), _) => {
            let line = repeat[0].as_str().expect("a line");
            let count = repeat[1].as_u64().expect("a count");
            line.repeat(usize::try_from(count).expect("a count that fits"))
        }
        (_, _, Some(file)) => {
            return After::File(sandbox.path().join(file.as_str().expect("a file name")));
        }
        _ => panic!("no after text in {spec:?}"),
    };
    if in_memory {
        return After::Text(text);
    }
    After::File(sandbox.put("after-text", text))
}

fn request(sandbox: &Sandbox, scenario: &Scenario, in_memory: bool) -> LintRequest {
    let (form, kind) = match &scenario.after {
        Some(spec) if scenario.form == "path" => {
            let after = after(sandbox, spec, in_memory);
            let path = scenario.target.clone();
            (LintForm::Proposed { path, after }, FormKind::Path)
        }
        _ => {
            let revision = scenario.target.clone();
            (
                LintForm::Revision {
                    revision,
                    limits: None,
                },
                FormKind::Since,
            )
        }
    };
    let checks = PairSelection::from_names(&scenario.checks, kind).expect("a pair selection");
    LintRequest {
        form,
        checks,
        budget: None,
    }
}

// A fresh tag cache stores the blocks that a re-measure gives, so a lookup that always misses
// stands in for it.
fn judged(scenario: &Scenario, in_memory: bool) -> Expected {
    let sandbox = Sandbox::new();
    for step in &scenario.steps {
        sandbox.apply(step);
    }
    let mut services = sandbox.services(sandbox.path());
    if scenario.budget.as_deref() == Some("zero") {
        services.walk_budget = Duration::ZERO;
    }
    let root = sandbox
        .path()
        .join(scenario.root.as_deref().unwrap_or("repo"));
    let repo = Repo::load(&services, &root).expect("the repository loads");
    let request = request(&sandbox, scenario, in_memory);
    let found = if scenario.cache.as_deref() == Some("fresh") {
        let mut lookup = |_: &str, _: &str, _| Stored::Miss;
        let mut units = |_: &str, _: &str, _| StoredUnits::Miss;
        let source = BlockSource {
            cached: true,
            lookup: &mut lookup,
            units: &mut units,
        };
        lint_with(&services, &repo, source, &request)
    } else {
        let tags = Tags::open(&services, &repo).value;
        let tags = tags.expect("the cache root is known");
        assert!(!tags.cached(), "{}: no tag cache", scenario.name);
        lint(&services, &repo, &tags, &request)
    };
    shown(&sandbox, found)
}

#[test]
fn each_proposed_scenario_gives_the_reference_report_from_a_file_and_from_memory() {
    let scenarios = buildable_cases("lint", "proposed", |scenario: &Scenario| &scenario.steps);
    for scenario in &scenarios {
        assert_eq!(
            judged(scenario, false),
            scenario.expected,
            "{}",
            scenario.name
        );
        let from_file = scenario
            .after
            .as_ref()
            .is_some_and(|spec| spec.contains_key("file"));
        if !from_file {
            assert_eq!(
                judged(scenario, true),
                scenario.expected,
                "{} in memory",
                scenario.name
            );
        }
    }
}

#[test]
fn each_revision_scenario_gives_the_reference_report() {
    let scenarios: Vec<Scenario> = io::testing::cases(MANIFEST_DIR, "lint", "revision");
    for scenario in &scenarios {
        assert_eq!(
            judged(scenario, false),
            scenario.expected,
            "{}",
            scenario.name
        );
    }
}

#[test]
fn a_run_without_clone_delta_never_reads_a_stored_block() {
    let sandbox = Sandbox::new();
    let root = sandbox.repo("repo", &[("app.py", "x = 1\n")]);
    sandbox.put("repo/lib.py", "y = 2\n");
    let services = sandbox.services(sandbox.path());
    let repo = Repo::load(&services, &root).expect("the repository loads");
    let mut lookup = |path: &str, _: &str, _| panic!("{path}: no clone_delta, no index");
    let mut units = |_: &str, _: &str, _| StoredUnits::Miss;
    let source = BlockSource {
        cached: true,
        lookup: &mut lookup,
        units: &mut units,
    };
    let request = LintRequest {
        form: LintForm::Revision {
            revision: "HEAD".to_owned(),
            limits: None,
        },
        checks: PairSelection::edited_files(),
        budget: None,
    };

    let found = lint_with(&services, &repo, source, &request).value;
    let found = found.expect("a report");

    let checks: Vec<&str> = found.candidates[0]
        .findings
        .iter()
        .map(|row| row.finding.check)
        .collect();
    assert_eq!(checks, ["contract_drift"]);
}

#[test]
fn a_relative_after_file_with_an_unread_cwd_gives_the_new_side_row() {
    let sandbox = Sandbox::new();
    let root = sandbox.repo("repo", &[("app.py", "x = 1\n")]);
    let mut services = sandbox.services(sandbox.path());
    let unread = crate::EnvConfig::with_unread_cwd([], &std::io::Error::from_raw_os_error(2));
    services.cwd = Err(unread.cwd().expect_err("the cwd is unread").clone());
    let repo = Repo::load(&services, &root).expect("an absolute root needs no cwd");
    let tags = Tags::open(&services, &repo).value;
    let tags = tags.expect("the cache root is known");
    let request = LintRequest {
        form: LintForm::Proposed {
            path: "app.py".to_owned(),
            after: After::File(std::path::PathBuf::from("after.py")),
        },
        checks: PairSelection::edited_files(),
        budget: None,
    };

    let found = lint(&services, &repo, &tags, &request).value;
    let found = found.expect("a report");

    let rows = &found.candidates[0].findings;
    let messages: Vec<&str> = rows
        .iter()
        .map(|row| row.finding.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "not checked: the proposed text for app.py was not read (unreadable: No such file or \
             directory), so no pair check compared this file."
        ]
    );
}

const HELPERS: &str = "def read_text(path):\n    return path\n\n\ndef parse(text):\n    return text\n\n\n\
                       def check(value):\n    return value\n";
const LOADER: &str = "from helpers import check, parse, read_text\n\n\ndef load_config(path):\n    \
                      value = parse(read_text(path))\n    check(value)\n    return value\n";
const SETTINGS: &str = "from helpers import check, parse, read_text\n\n\ndef load_settings(where):\n    \
                        raw = read_text(where)\n    if raw:\n        check(parse(raw))\n    return raw\n";

// The report of `lint --since HEAD --only callee_overlap` on the repository at `root`.
fn callee_report(services: &crate::Services, root: &Path) -> LintReport {
    since_report(services, root, &["callee_overlap"])
}

// The report of `lint --since HEAD --only <checks>` on the repository at `root`.
fn since_report(services: &crate::Services, root: &Path, checks: &[&str]) -> LintReport {
    limited_report(services, root, checks, None)
}

fn limited_report(
    services: &crate::Services,
    root: &Path,
    checks: &[&str],
    limits: Option<RevisionLimits>,
) -> LintReport {
    let repo = Repo::load(services, root).expect("the repository loads");
    let names: Vec<String> = checks.iter().map(|check| (*check).to_owned()).collect();
    let request = LintRequest {
        form: LintForm::Revision {
            revision: "HEAD".to_owned(),
            limits,
        },
        checks: PairSelection::from_names(&names, FormKind::Since).expect("a selection"),
        budget: None,
    };
    let mut lookup = |_: &str, _: &str, _| Stored::Miss;
    let mut units = |_: &str, _: &str, _| StoredUnits::Miss;
    let source = BlockSource {
        cached: true,
        lookup: &mut lookup,
        units: &mut units,
    };
    let found = lint_with(services, &repo, source, &request);
    assert_eq!(found.diagnostics, Vec::<String>::new());
    found.value.expect("a report")
}

// A monotonic clock that moves one second at each read, so any deadline check sees time pass.
struct Ticking {
    now: Mutex<Instant>,
}

impl kernel::Clock for Ticking {
    fn wall(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH
    }

    fn now(&self) -> Instant {
        let mut now = self
            .now
            .lock()
            .expect("no test panics while it holds the lock");
        *now += Duration::from_secs(1);
        *now
    }
}

// The rows of a --since run of callee_overlap over a repository that adds settings.py.
fn callee_rows(budget: Duration, clock: Arc<dyn kernel::Clock>) -> Vec<(String, String)> {
    let sandbox = Sandbox::new();
    let root = sandbox.repo("repo", &[("helpers.py", HELPERS), ("loader.py", LOADER)]);
    sandbox.put("repo/settings.py", SETTINGS);
    let mut services = sandbox.services(sandbox.path());
    services.walk_budget = budget;
    services.clock = clock;
    let report = callee_report(&services, &root);
    report.candidates[0]
        .findings
        .iter()
        .map(|row| (row.finding.location(), row.finding.message.clone()))
        .collect()
}

#[test]
fn a_since_run_of_callee_overlap_names_the_existing_function_that_the_new_one_copies() {
    let pinned = Arc::new(PinnedClock::at(SystemTime::UNIX_EPOCH));
    let rows = callee_rows(Duration::from_secs(10), pinned);
    assert_eq!(
        rows,
        [(
            "settings.py:4".to_owned(),
            "`load_settings` calls 3 of the 3 functions that `load_config` calls, but it does not \
             call `load_config`. If the two do one job, call `load_config` and remove the copy. If \
             they only use the same helpers, ignore this row."
                .to_owned()
        )]
    );
}

// The call to `h1` binds the helper and its namesake in the test module; only the helper counts.
#[test]
fn a_test_function_that_a_call_binds_is_not_a_callee() {
    let helpers = "fn h1() -> i64 {\n    1\n}\n\nfn h2() -> i64 {\n    2\n}\n\nfn h3() -> i64 {\n    3\n}\n\n\
                   pub fn g() -> i64 {\n    h1() + h2() + h3()\n}\n\n\
                   #[cfg(test)]\nmod tests {\n    fn h1() -> i64 {\n        4\n    }\n}\n";
    let sandbox = Sandbox::new();
    let root = sandbox.repo("repo", &[("src/a.rs", helpers)]);
    let added = format!("{helpers}\npub fn f() -> i64 {{\n    h3() * h2() - h1()\n}}\n");
    sandbox.put("repo/src/a.rs", added);
    let services = sandbox.services(sandbox.path());
    let report = callee_report(&services, &root);
    let messages: Vec<&str> = report.candidates[0]
        .findings
        .iter()
        .map(|row| row.finding.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "`f` calls 3 of the 3 functions that `g` calls, but it does not call `g`. If the two do \
          one job, call `g` and remove the copy. If they only use the same helpers, ignore this \
          row."
        ]
    );
}

#[test]
fn a_callee_overlap_run_past_its_budget_gives_one_stopped_row_and_no_finding() {
    let ticking = Arc::new(Ticking {
        now: Mutex::new(Instant::now()),
    });
    let rows = callee_rows(Duration::ZERO, ticking);
    assert_eq!(
        rows,
        [(
            "(repository)".to_owned(),
            "not checked: callee_overlap stopped at its time budget of 0 s before it read the \
             calls of every function in the repository, so it compared no function."
                .to_owned()
        )]
    );
}

// The files below `dir`, as paths relative to it, in sorted order.
fn tree_files(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(at) = pending.pop() {
        for entry in std::fs::read_dir(&at).unwrap_or_else(|error| panic!("{at:?}: {error}")) {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path.strip_prefix(dir).expect("below the fixture");
                found.push(relative.to_str().expect("a UTF-8 path").to_owned());
            }
        }
    }
    found.sort();
    found
}

#[derive(Deserialize)]
struct Planted {
    positives: Vec<PlantedPair>,
    negatives: Vec<PlantedPair>,
}

#[derive(Deserialize)]
struct PlantedPair {
    kind: String,
    path: String,
    unit: String,
}

impl PlantedPair {
    fn place(&self) -> (&str, &str) {
        (self.path.as_str(), self.unit.as_str())
    }
}

const FIXTURES: &str = "../../tests/characterization/fixtures";
const LINT_GOLDENS: &str = "../../tests/characterization/goldens/lint";

// The M1 planted pairs of one fixture repository: base/ is committed, change/ is laid over it,
// and the run's report is the golden.
fn planted_report_equals_its_golden(name: &str) {
    let (fixture, report) = planted_report(name, "callee_overlap");
    let planted = std::fs::read_to_string(fixture.join("pairs.json")).expect("the planted pairs");
    let planted: Planted = serde_json::from_str(&planted).expect("a planted list");
    assert_rows_are_planted(name, &report, &planted);
}

// The report of `lint --since HEAD --only <check>` on one planted repository, which must equal
// its golden, and the fixture's directory.
fn planted_report(name: &str, check: &str) -> (PathBuf, LintReport) {
    let fixture: PathBuf = [MANIFEST_DIR, FIXTURES, name].iter().collect();
    let sandbox = Sandbox::new();
    sandbox.mkdir("repo");
    sandbox.apply(&[Value::from("init"), Value::from("repo")]);
    for side in ["base", "change"] {
        let from = fixture.join(side);
        for path in tree_files(&from) {
            sandbox.copy(&from.join(&path), &format!("repo/{path}"));
        }
        if side == "base" {
            sandbox.apply(&[Value::from("commit"), Value::from("repo")]);
        }
    }
    let services = sandbox.services(sandbox.path());
    let report = since_report(&services, &sandbox.path().join("repo"), &[check]);
    let text = to_text(&report, JsonForm::Indented).expect("a report serializes") + "\n";
    let golden: PathBuf = [MANIFEST_DIR, LINT_GOLDENS, &format!("{name}.lint.json")]
        .iter()
        .collect();
    let want = std::fs::read_to_string(&golden).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(text, want, "{name}");
    (fixture, report)
}

// Each row is a planted positive, and no row names a planted negative.
fn assert_rows_are_planted(name: &str, report: &LintReport, planted: &Planted) {
    let rows: Vec<(&str, &str)> = report.candidates[0]
        .findings
        .iter()
        .map(|row| match &row.detail {
            Some(checks::Detail::Overlap(share)) => {
                (row.finding.path.as_str(), share.unit.as_str())
            }
            other => panic!("{name}: a row that is no overlap: {other:?}"),
        })
        .collect();
    for negative in &planted.negatives {
        assert!(
            !rows.contains(&negative.place()),
            "{name}: a row names the {} negative",
            negative.kind
        );
    }
    let planted_positive =
        |row: &(&str, &str)| planted.positives.iter().any(|pair| pair.place() == *row);
    assert!(rows.iter().all(planted_positive), "{name}: {rows:?}");
}

#[test]
fn the_rust_planted_pairs_give_the_golden_rows_and_no_row_on_a_negative() {
    planted_report_equals_its_golden("callee_overlap_rust");
}

#[test]
fn the_python_planted_pairs_give_the_golden_rows_and_no_row_on_a_negative() {
    planted_report_equals_its_golden("callee_overlap_py");
}

#[derive(Deserialize)]
struct PlantedReuse {
    positives: Vec<ReusePair>,
    negatives: Vec<PlantedPair>,
}

#[derive(Deserialize)]
struct ReusePair {
    path: String,
    unit: String,
    other: String,
}

// Each row names a planted positive with its other function, every positive gives its row, and
// no row names a planted negative.
fn planted_reuse_equals_its_golden(name: &str) {
    let (fixture, report) = planted_report(name, "reuse_candidates");
    let planted = std::fs::read_to_string(fixture.join("pairs.json")).expect("the planted pairs");
    let planted: PlantedReuse = serde_json::from_str(&planted).expect("a planted list");
    let rows = reuse_rows(&report);
    for negative in &planted.negatives {
        assert!(
            !(rows.iter()).any(|row| (row.0.as_str(), row.1.as_str()) == negative.place()),
            "{name}: a row names the {} negative",
            negative.kind
        );
    }
    let positives: Vec<(String, String, String)> = (planted.positives.iter())
        .map(|pair| (pair.path.clone(), pair.unit.clone(), pair.other.clone()))
        .collect();
    assert_eq!(rows, positives_in_row_order(positives), "{name}");
}

// The (path, unit, other function) of each reuse row, in report order.
fn reuse_rows(report: &LintReport) -> Vec<(String, String, String)> {
    (report.candidates[0].findings.iter())
        .map(|row| match &row.detail {
            Some(checks::Detail::Reuse(share)) => (
                row.finding.path.clone(),
                share.unit.clone(),
                share.other.clone(),
            ),
            other => panic!("a row that is no reuse row: {other:?}"),
        })
        .collect()
}

// A report lists its rows by path, so the planted positives are compared in that order.
fn positives_in_row_order(
    mut positives: Vec<(String, String, String)>,
) -> Vec<(String, String, String)> {
    positives.sort();
    positives
}

#[test]
fn the_rust_planted_reuse_pairs_give_the_golden_rows_and_no_row_on_a_negative() {
    planted_reuse_equals_its_golden("reuse_rust");
}

#[test]
fn the_python_planted_reuse_pairs_give_the_golden_rows_and_no_row_on_a_negative() {
    planted_reuse_equals_its_golden("reuse_py");
}

// The proposed form resolves on a graph of the edited file, the rows' files and the manifests:
// it sees a direct import of the original, and misses one through a package's re-export.
#[test]
fn the_proposed_form_misses_a_call_through_a_reexport_and_sees_a_direct_one() {
    let fixture: PathBuf = [MANIFEST_DIR, FIXTURES, "reuse_py"].iter().collect();
    let proposed = ["client.py", "backup.py"];
    let sandbox = Sandbox::new();
    sandbox.mkdir("repo");
    sandbox.apply(&[Value::from("init"), Value::from("repo")]);
    for side in ["base", "change"] {
        let from = fixture.join(side);
        let laid = tree_files(&from).into_iter();
        for path in laid.filter(|path| side == "base" || !proposed.contains(&path.as_str())) {
            sandbox.copy(&from.join(&path), &format!("repo/{path}"));
        }
        if side == "base" {
            sandbox.apply(&[Value::from("commit"), Value::from("repo")]);
        }
    }
    let services = sandbox.services(sandbox.path());
    let repo = Repo::load(&services, &sandbox.path().join("repo")).expect("the repository loads");
    let change = fixture.join("change");
    let through = (
        "client.py".to_owned(),
        "fetch_users".to_owned(),
        "fetch_rows".to_owned(),
    );
    assert_eq!(
        proposed_rows(&services, &repo, &change, "client.py"),
        [through]
    );
    assert_eq!(proposed_rows(&services, &repo, &change, "backup.py"), []);
}

// The reuse rows of `lint --path <path> --after <change/path>` with a tag cache that misses.
fn proposed_rows(
    services: &crate::Services,
    repo: &Repo,
    change: &Path,
    path: &str,
) -> Vec<(String, String, String)> {
    let after = std::fs::read_to_string(change.join(path)).expect("a text");
    let request = LintRequest {
        form: LintForm::Proposed {
            path: path.to_owned(),
            after: After::Text(after),
        },
        checks: PairSelection::from_names(&["reuse_candidates".to_owned()], FormKind::Path)
            .expect("a selection"),
        budget: None,
    };
    let mut lookup = |_: &str, _: &str, _| Stored::Miss;
    let mut units = |_: &str, _: &str, _| StoredUnits::Miss;
    let source = BlockSource {
        cached: true,
        lookup: &mut lookup,
        units: &mut units,
    };
    let found = lint_with(services, repo, source, &request).value;
    reuse_rows(&found.expect("a report"))
}

#[derive(Deserialize)]
struct PlantedImports {
    positives: Vec<PlantedImport>,
    negatives: Vec<PlantedImport>,
}

#[derive(Deserialize)]
struct PlantedImport {
    kind: String,
    via: Option<String>,
    path: String,
    function: String,
    module: String,
}

// Each row is a planted positive with its via, and no row names a planted negative.
#[test]
fn the_planted_imports_give_the_golden_rows_and_no_row_on_a_negative() {
    let name = "cycle_dodge_py";
    let (fixture, report) = planted_report(name, "cycle_dodge");
    let planted = std::fs::read_to_string(fixture.join("planted.json")).expect("the planted list");
    let planted: PlantedImports = serde_json::from_str(&planted).expect("a planted list");
    let rows: Vec<(&str, &str, &str, &str)> = report.candidates[0]
        .findings
        .iter()
        .map(|row| match &row.detail {
            Some(checks::Detail::Dodge(dodge)) => (
                row.finding.path.as_str(),
                dodge.function.as_str(),
                dodge.module.as_str(),
                dodge.via.as_str(),
            ),
            other => panic!("{name}: a row that is no dodge: {other:?}"),
        })
        .collect();
    let place = |import: &PlantedImport| (import.path.clone(), import.function.clone());
    for negative in &planted.negatives {
        let named = |row: &&(&str, &str, &str, &str)| (row.0.to_owned(), row.1.to_owned());
        assert!(
            !rows
                .iter()
                .map(|row| named(&row))
                .any(|at| at == place(negative)),
            "{name}: a row names the {} negative",
            negative.kind
        );
    }
    let positives: Vec<(&str, &str, &str, &str)> = (planted.positives.iter())
        .map(|import| {
            let via = import.via.as_deref().expect("a positive names its via");
            (&*import.path, &*import.function, &*import.module, via)
        })
        .collect();
    assert_eq!(rows.len(), positives.len(), "{name}: {rows:?}");
    assert!(
        rows.iter().all(|row| positives.contains(row)),
        "{name}: {rows:?}"
    );
}

const LOADER_A: &str = "import b\n\n\ndef f():\n    return b.x\n";
const LOADER_B: &str = "x = 1\n\n\ndef g():\n    return 2\n";
const LATE_B: &str = "x = 1\n\n\ndef g():\n    import a\n\n    return a.f()\n";

// A line separator in a one-line string fails Python's tokenizer, and the parser accepts it.
const TOKENIZER_B: &str =
    "LABEL = \"left\u{2028}right\"\nx = 1\n\n\ndef g():\n    import a\n\n    return a.f()\n";
// `def g(:` leaves only a MISSING token in the tree, so the facts hold no error span.
const MISSING_B: &str = "x = 1\n\n\ndef g(:\n    import a\n\n    return a.f()\n";
const BROKEN_B: &str = "x = 1\n\n\ny = x x\n\n\ndef g():\n    import a\n\n    return a.f()\n";

// The rows of a --since run of cycle_dodge over a repository whose b.py becomes `late_b`, while
// a.py imports b.py at load.
fn dodge_rows(late_b: &str, budget: Duration, clock: Arc<dyn kernel::Clock>) -> Vec<String> {
    let sandbox = Sandbox::new();
    let root = sandbox.repo("repo", &[("a.py", LOADER_A), ("b.py", LOADER_B)]);
    sandbox.put("repo/b.py", late_b);
    let mut services = sandbox.services(sandbox.path());
    services.walk_budget = budget;
    services.clock = clock;
    let report = since_report(&services, &root, &["cycle_dodge"]);
    let rows = report.candidates[0].findings.iter();
    rows.map(|row| format!("{} {}", row.finding.location(), row.finding.message))
        .collect()
}

#[test]
fn a_since_run_of_cycle_dodge_names_the_import_and_the_chain_back() {
    let pinned = Arc::new(PinnedClock::at(SystemTime::UNIX_EPOCH));
    let rows = dodge_rows(LATE_B, Duration::from_secs(10), pinned);
    assert_eq!(
        rows,
        [
            "b.py:5 The import of `a` in `g` runs only when the function runs. At module level it \
             closes this import cycle: b.py -> a.py -> b.py. Break the cycle: move the shared code \
             to a module that both files import, or invert the dependency."
        ]
    );
}

#[test]
fn a_cycle_dodge_run_past_its_budget_gives_one_stopped_row_and_no_finding() {
    let ticking = Arc::new(Ticking {
        now: Mutex::new(Instant::now()),
    });
    let rows = dodge_rows(LATE_B, Duration::ZERO, ticking);
    assert_eq!(
        rows,
        [
            "(repository) not checked: cycle_dodge stopped at its time budget of 0 s before it \
             read the imports of every file in the repository, so it compared no import."
        ]
    );
}

// cycle_dodge reads the facts, so only an error span in the facts of a side keeps the file out.
#[test]
fn a_cycle_dodge_side_is_not_compared_only_when_its_facts_hold_a_syntax_error() {
    let rows = |late_b| {
        let pinned = Arc::new(PinnedClock::at(SystemTime::UNIX_EPOCH));
        dodge_rows(late_b, Duration::from_secs(10), pinned)
    };
    for (late_b, at) in [(TOKENIZER_B, "b.py:6"), (MISSING_B, "b.py:5")] {
        let found = rows(late_b);
        let head = format!("{at} The import of `a` in `g` runs only");
        assert!(found.len() == 1 && found[0].starts_with(&head), "{found:?}");
    }
    assert_eq!(
        rows(BROKEN_B),
        [
            "b.py not checked: cycle_dodge did not compare b.py, because its text after the change \
             does not parse. b.py does not parse: the first syntax error is at line 4. Imports are \
             compared only in a file that parses. Fix the syntax error, then run the check again."
        ]
    );
}

// The two tree checks of one run read one scan, and each gives its own rows in check order.
#[test]
fn a_run_of_both_tree_checks_gives_the_rows_of_each() {
    let sandbox = Sandbox::new();
    let files = [
        ("helpers.py", HELPERS),
        ("loader.py", LOADER),
        ("a.py", LOADER_A),
        ("b.py", LOADER_B),
    ];
    let root = sandbox.repo("repo", &files);
    sandbox.put("repo/settings.py", SETTINGS);
    sandbox.put("repo/b.py", LATE_B);
    let services = sandbox.services(sandbox.path());
    let report = since_report(&services, &root, &["callee_overlap", "cycle_dodge"]);
    let rows: Vec<(String, &str)> = report.candidates[0]
        .findings
        .iter()
        .map(|row| (row.finding.location(), row.finding.check))
        .collect();
    assert_eq!(
        rows,
        [
            ("settings.py:4".to_owned(), "callee_overlap"),
            ("b.py:5".to_owned(), "cycle_dodge")
        ]
    );
}

const LONG_COMMENT: &str = "# one\n# two\n# three\nx = 1\n";

// The path and the message of each row of `--since HEAD --only comment_delta` with `limits`, over a
// repository whose three new files each hold a three-line comment.
fn limited_rows(limits: RevisionLimits, big: Option<&str>) -> Vec<(String, String)> {
    let sandbox = Sandbox::new();
    let root = sandbox.repo("repo", &[("base.py", "x = 0\n")]);
    for name in ["c.py", "a.py", "b.py"] {
        sandbox.put(&format!("repo/{name}"), LONG_COMMENT);
    }
    if let Some(text) = big {
        sandbox.put("repo/big.py", text);
    }
    let services = sandbox.services(sandbox.path());
    let report = limited_report(&services, &root, &["comment_delta"], Some(limits));
    (report.candidates[0].findings.iter())
        .map(|row| (row.finding.path.clone(), row.finding.message.clone()))
        .collect()
}

#[test]
fn a_file_limit_compares_the_first_files_in_path_order_and_names_the_rest() {
    let limits = RevisionLimits {
        max_files: 2,
        max_bytes: 1_000,
        submodules: Submodules::WithWorkTrees,
    };

    let rows = limited_rows(limits, None);

    let skipped = "not checked: the run compares at most 2 changed files, so no pair check \
                   compared 1 of them.";
    let run = "3-line comment; why-comments run 1-2 lines";
    let expected = [("", skipped), ("a.py", run), ("b.py", run)];
    let expected: Vec<(String, String)> = (expected.iter())
        .map(|(path, message)| ((*path).to_owned(), (*message).to_owned()))
        .collect();
    assert_eq!(rows, expected);
}

#[test]
fn a_byte_limit_skips_a_file_over_it_and_says_so() {
    let limits = RevisionLimits {
        max_files: 300,
        max_bytes: 100,
        submodules: Submodules::WithWorkTrees,
    };
    let big = format!("{LONG_COMMENT}{}", "y = 2\n".repeat(40));

    let rows = limited_rows(limits, Some(&big));

    let over = "not checked: big.py is over 100 bytes, so no pair check compared this file.";
    assert!(
        rows.contains(&("big.py".to_owned(), over.to_owned())),
        "{rows:?}"
    );
    let paths: Vec<&str> = rows.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(paths, ["big.py", "a.py", "b.py", "c.py"]);
}

// A deleted file gives no finding, so it takes no place under the file limit.
#[test]
fn a_file_limit_drops_each_deleted_file_before_it_counts() {
    let sandbox = Sandbox::new();
    let committed = [
        ("a.py", "x = 0\n"),
        ("b.py", "x = 0\n"),
        ("c.py", "x = 0\n"),
    ];
    let root = sandbox.repo("repo", &committed);
    for (name, _) in committed {
        let removed = io::remove_file(&root.join(name)).expect("a committed file to delete");
        assert!(removed, "{name} was not on disk");
    }
    sandbox.put("repo/z.py", LONG_COMMENT);
    let limits = RevisionLimits {
        max_files: 1,
        max_bytes: 1_000,
        submodules: Submodules::WithWorkTrees,
    };
    let services = sandbox.services(sandbox.path());

    let report = limited_report(&services, &root, &["comment_delta"], Some(limits));

    let [candidate] = report.candidates.as_slice() else {
        panic!("one candidate: {report:?}");
    };
    let rows: Vec<(&str, &str)> = (candidate.findings.iter())
        .map(|row| (row.finding.path.as_str(), row.finding.message.as_str()))
        .collect();
    assert_eq!(
        rows,
        [("z.py", "3-line comment; why-comments run 1-2 lines")]
    );
    assert_eq!(candidate.skipped_files, 0);
}

#[test]
fn a_file_limit_counts_the_files_it_leaves_out() {
    let sandbox = Sandbox::new();
    let root = sandbox.repo("repo", &[("base.py", "x = 0\n")]);
    for name in ["a.py", "b.py", "c.py"] {
        sandbox.put(&format!("repo/{name}"), LONG_COMMENT);
    }
    let limits = RevisionLimits {
        max_files: 1,
        max_bytes: 1_000,
        submodules: Submodules::WithWorkTrees,
    };
    let services = sandbox.services(sandbox.path());

    let report = limited_report(&services, &root, &["comment_delta"], Some(limits));

    assert_eq!(report.candidates[0].skipped_files, 2);
    let json = serde_json::to_value(&report).expect("the report serializes");
    assert_eq!(json["candidates"][0].get("skipped_files"), None);
}

// `lint --since` sets no limits, so a submodule with a dirty work tree still gives its row.
#[test]
fn a_dirty_submodule_gives_its_row_with_no_limits_and_none_when_only_commits_compare() {
    let sandbox = Sandbox::new();
    let source = sandbox.repo("source", &[("s.py", "x = 1\n")]);
    let root = sandbox.repo("repo", &[("base.py", "x = 0\n")]);
    let origin = source.to_str().expect("a UTF-8 sandbox path");
    let add = ["-c", "protocol.file.allow=always", "submodule", "add"];
    sandbox.git(&root, &[&add[..], &["--quiet", origin, "sub"]].concat());
    sandbox.git(&root, &["commit", "--quiet", "-m", "submodule"]);
    sandbox.put("repo/sub/s.py", "x = 2\n");
    sandbox.put("repo/a.py", LONG_COMMENT);
    let services = sandbox.services(sandbox.path());
    let paths = |limits| -> Vec<String> {
        let report = limited_report(&services, &root, &["comment_delta"], limits);
        let rows = report.candidates[0].findings.iter();
        rows.map(|row| row.finding.path.clone()).collect()
    };
    let limits = RevisionLimits {
        max_files: 300,
        max_bytes: 1_000,
        submodules: Submodules::CommitsOnly,
    };

    assert_eq!(paths(None), ["sub", "a.py"]);
    assert_eq!(paths(Some(limits)), ["a.py"]);
}
