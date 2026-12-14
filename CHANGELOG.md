# Changelog

## Unreleased

### Changed

- **CI runs on Linux only, one job per gate, side by side.** CI runs on a
  pull request and on a push to main, not twice for each push. The tests
  run in four nextest partitions, the cargo-public-api binary comes from a
  cache instead of a source build, and the gate self-test runs in 13
  shards (`SELFTEST_SHARD=0` to `12`), only when the change touches a gate,
  a policy file or a file that the self-test reads. `CI verdict` collects
  every job, and it is the one check that branch protection requires.
- **Release runs on a push to main, on a `v*` tag, on a pull request that
  changes the release pipeline, and by hand.** A push to main builds the 4
  wheels, the sdist and the release-profile clippy and saves their caches,
  so that the tag's builds reuse them. Each wheel job installs and runs its
  own wheel. The release-profile test matrix is gone: CI tests the dev
  profile, and the release-profile clippy and the wheel builds compile the
  release profile.
- **The x86_64 macOS wheel builds on the Apple-silicon runner**, with the
  `x86_64-apple-darwin` target, and Rosetta runs its install check in an
  x86_64 Python. On the Intel runner, the same cold wheel step took 287 s
  and 663 s in two runs of pull request 84.
- **A release is one commit, "Release X"**, with the dated changelog entry,
  the version and the lock. AGENTS.md says so.

### Fixed

- **The Linux wheel build installs the Rust toolchain before pip builds
  maturin.** The maturin source build ran cargo under the repository root,
  where `rust-toolchain.toml` started a second install of the toolchain,
  and the tag run of 0.11.0rc4 failed once on the half-installed result.

## 0.11.0rc4 -- 2026-12-12

### Added

- **The MCP server serves a linked git worktree of a listed root, with no
  roots line of its own.** A `repo_root` that is not a listed root is
  served when it is a folder inside a listed root's folder, that root's
  `git worktree list` names it and does not mark it prunable, and git in it
  reports the folder as its top level and the root's common git directory
  as its own. The answer comes from the worktree's own files and HEAD,
  uncommitted changes included, under a tag cache of its own. A `.git` file
  planted in another folder, a worktree outside the root's folder, a
  worktree whose `.git` names another repository, and a removed worktree
  are refused. When `git worktree remove` or `git worktree prune` drops the
  entry, the server stops serving the folder. A call that names such a
  folder runs up to three git commands, each limited to 2 s, for each
  listed root whose folder holds it. A listed root runs none. The receipt
  names the repository of an answer from a worktree, also on a server with
  one root. The `repo_root` description and the not-allowed refusal say so.

### Changed

- **CI's erosion gate checks comment_delta, with the 0.11.0rc3 gate binary.**
  `.github/gate/requirements.txt` pins the 4 rc3 wheels by hash, and
  `cargo xtask erosion` runs `comment_delta` in a call of its own. That call
  fails on each row whose severity `FAIL_ON` lists, except a `not_checked`
  row whose reason is `no_comment_rules`: a language with no rules for a
  group, such as bash for docs and suppressions, gives one such row for each
  edited file, and the gate names their count on stderr. Any other
  `not_checked` comment row still fails. On this tree the rc3 gate gives no
  findings and passes the health ratchet. The gate self-test gains two rows:
  a 3-line comment run fails the gate, and a bash edit passes it.
- **A shell-write report of erosion-scan names a finding again after a write
  changes its file.** The report-once marker of a finding now also holds the
  sha256 of the file's text, so a later write to the file reports its
  findings again, and a write to another file does not. A Stop report still
  names every finding on disk.

### Fixed

- **Cargo.lock moves five crates that `cargo deny check` refused.**
  serde_json 1.0.152 to 1.0.157, for RUSTSEC-2026-0649, RUSTSEC-2026-0650
  and RUSTSEC-2026-0659. serde, serde_core and serde_derive 1.0.229 to
  1.0.230, and pin-project-lite 0.2.17 to 0.2.19, because those versions
  are yanked. No manifest changed.
- **The README installs 0.11.0rc3.** It named 0.11.0rc1 as the current
  pre-release.
- **erosion-scan reads back a marked root whose path is not UTF-8.** A
  marker holds the root path's bytes, which the Stop scan read as UTF-8 and
  dropped otherwise.
- **Two tests no longer fail under load or after a killed run.**
  `io::testing::Tree::new` takes the next name when a directory of an
  earlier run holds its name (the temporary folder held 89 stale ones), and
  the two-permit case of the MCP gate test waits the read limit, not 200 ms,
  for the call that must start.
- **CI does less work per push, and the macOS job no longer runs out of
  time.** Main's macOS CI job failed on 2026-11-27 and 2026-11-29: the gate
  self-test ran past its row deadlines, and on 2026-11-29 the job also ran
  past its 60-minute timeout. One warm push (15fc679) used 128.8 minutes of
  job time, and its slowest job took 35.9 minutes, of which the self-test
  took 27.3.
  The self-test now runs in a CI job of its own (`<os> / gate self-test`),
  on every push to main and on a change to a path that a gate or a
  self-test row can read. A `CI verdict` job, which branch protection
  requires, fails when any CI job fails, so a failed self-test still blocks
  a merge. Its 10 ground-truth rows planted their violations
  in `kernel`, so each rebuilt the workspace (840 of 1,637 s on Linux): 8
  now plant in the agentless-mcp-server bin, which no other target depends
  on, and the 2 root-manifest rows run last. Its base test row ran every
  test, as the checks job does: it now runs the tests of `kernel`, the one
  package that its violation row tests. Locally, the self-test went from
  2,798 s to 1,747 s, and 6 of the 10 ground-truth rows from full rebuilds
  to 1 to 10 s each. In the first CI runs of this change, with no cache, the
  Linux checks job took 8.0 to 8.4 minutes and the Linux self-test 14.6 to
  17.1, and on macOS 14.4 to 16.6 and 19.6 to 30.7. The self-test step on
  Linux went from 1,637 s to 790 to 930 s.
  `cargo insta test --test-runner nextest` built the workspace a second time
  for doc tests (37 to 69 s per call), and the workspace has none (19
  crates, 0 tests): each call passes `--disable-nextest-doctest`.
  rust-cache saves only from a job that passes, and a run restores only the
  entries of its own ref and of main, so with main's macOS job failing, the
  pull request, tag and main runs compiled 323 to 356 crates, against 165
  with a cache. Only main saves now, which also keeps the repository under
  the 10 GB cache limit (10,706 MB on 2026-11-29).
  The Release workflow ran the release-profile clippy and tests on 4 targets
  on every push (48 minutes of job time, 27 on the Intel Mac). They now run
  on a pull request, on main and on a `v*` tag.
  In the self-test, clippy and public-api build the workspace, so they join
  the build deadline, which rises from 420 s to 560 s because the first
  ground-truth row now builds every test binary: at least 1.5 x the slowest
  cold macOS run of each (120 s, 213 s and about 370 s, CI run 46226985160).

## 0.11.0rc3 -- 2026-11-28

### Added

- **`comment_delta`, the comment check, blocks in the erosion gate by
  default.** It reports each comment finding that an edit adds: a lint
  suppression, a banner comment, an own-line comment run or a block comment
  over 2 lines, a docstring on a Python function whose name starts with `_`,
  an `Args:`/`Returns:`/`Raises:` section in a public docstring, JSDoc
  `@param`/`@returns`/`@throws` tags, a Rust `allow`, `expect`,
  `rustfmt::skip` or `cfg_attr` suppression attribute, a Rust doc comment on
  a trait-impl item or on an item that is not bare `pub`, and a
  `# Arguments`/`# Returns` section in a Rust doc comment. A finding's key is
  its rule and its text with no line, and old and new keys compare as
  multisets per file, as `~/.claude/hooks/comment_rules.py` does, so a moved
  comment is no finding. The rows for Python, JavaScript, TypeScript, TSX and
  Rust live in `crates/prompts/data/comment_rules.json`. bash, C, C++, Java
  and Lua have run, block and banner rows too, with their doc forms exempt
  (Doxygen `///`, `//!`, `/**` and `/*!`, Javadoc `/**`, Lua `---` and
  `--[[--`) and their directives exempt (a shebang, `# shellcheck source=`,
  and `clang-format off` and `on`) (U2). The Rust rules read
  the tree-sitter parse with every comment and string literal blanked, and
  port the reference's scope walk: trait and enum members take the parent's
  visibility, `macro_rules!` needs `#[macro_export]`, and macro bodies,
  groups and the items of clap, schemars, pyo3 and rmcp attributes are
  exempt. Every other language file declares a gap per rule group
  (`follow_up` for the doc and suppression groups of bash, c, cpp, java and
  lua; `doc_attachment` for go and
  ruby; `tier_two`; and `data_language`), and a tier-1 file in such a
  language gives one `not_checked` row per group with the gap
  `no_comment_rules`, which the hook logs under `off_by_config`. The check is opt-in in `lint`: only `--only
  comment_delta` runs it. `GatedCheck::CommentDelta` has the built-in mode
  `block`, and a block by it ends with the four rule lines of
  `comment_gate.py` and "Delete the flagged text, then retry the edit. Do not
  reword it." gate-report tracks its findings by `detail.key` and the new
  `observed.comment_keys` (plan D3, U1a and U1b). The 50 cases of
  `crates/checks/fixtures/comments.json` hold the outcomes that
  `comment_rules.py` gives on each case, recorded once. A parity run of the
  check and `comment_rules.py` over the 4,161 local `.py`, `.js`, `.ts`,
  `.tsx` and `.rs` files, each as a new file and against its text at `HEAD~5`
  or its first commit (8,134 comparisons), agreed on the key multisets of
  8,132. The 2 others are files over the 1 MB per-file cap, which agentless
  does not read. Three mutations of each of the 853 Rust files (each bare
  `pub` removed, each made `pub(crate)`, and a `# Arguments` line after each
  `///` line) agreed on all 2,559, with 4,078 non-public and 4,046 section
  findings.
- **`linter_delta`, the per-file linter check, with a ruff row (PB-86,
  plan D4, U3).** It runs the repository's own linter on the old and the new
  text of each edited file and reports each finding that the edit adds, as
  an advisory row with the code, the message, and the linter's fix when it
  gives one. A finding's key is its code and its source line with whitespace
  collapsed; every syntax-error finding of one text is one key; old and new
  keys compare as multisets, so a finding on a moved line is no finding. The
  rows live in `crates/prompts/data/linter_rules.json`: python has the ruff
  row, and every other language file declares a gap (`follow_up`,
  `tier_two`, `data_language`), which a test requires. ruff runs as
  `<root>/.venv/bin/ruff` only when that file resolves inside the root and
  the index holds nothing at `.venv`, below it, or at the resolved file, in
  any letter case (the new `Git::tracks`, one `ls-files --cached` call with
  a `:(literal,icase)` pathspec), so a committed program, a committed
  symlink, or a submodule at `.venv` never runs on the first edit after a
  clone. Otherwise, and when git cannot answer, `ruff` runs from `PATH`,
  never `uv run`, from the root with only `HOME` and the absolute entries of
  `PATH`, since an empty or relative entry would search the root. It runs
  as `ruff check --force-exclude --stdin-filename=REL --output-format json
  --exit-zero -`, and only when a `ruff.toml`, `.ruff.toml`, or a
  `pyproject.toml` whose TOML has a
  `tool.ruff` key is in the file's folder or above it, up to the root. Each
  run gets the lesser of 2 s and half the time the call has left
  (`LintRequest.budget`, which the hook sets to its lint budget). No config
  (`no_linter_config`) and no program (`no_linter_binary`) are off by config;
  a non-zero exit, a timeout, a spent budget, or output that does not parse
  is a `linter_failed` gap whose message holds the exit status and the first
  stderr line. stdout parses only on exit 0, into typed findings; the parser
  tests run on recorded JSON of ruff 0.15.16, 0.16.3 and 0.17.6
  (`crates/checks/fixtures/ruff.json`). The check is opt-in in `lint` and
  keeps every path in a language with a linter row, tests and fixtures
  included, since ruff's own config excludes paths. `GatedCheck::LinterDelta`
  has the built-in mode `advisory`, and its block fix line is the shared
  "Change the code as each blocking finding says". gate-report tracks its
  findings by `detail.code` and `detail.key` and the new
  `observed.linter_keys`. Every test uses a fake runner: no test starts ruff.
- **`io::Spec` takes an optional stdin input.** The runner writes it on its
  own thread while it reads stdout and stderr, all under the one timeout, so
  a child that never reads stdin cannot stall the write; a child that closes
  stdin early keeps its output. Tests cover a 1 MiB input through `cat`, a
  child that exits without reading, and one that sleeps without reading.

- **`hook erosion-scan`, the erosion gate for writes that skip Write and Edit
  (U4).** It runs on `PostToolUse` for `Bash`, on `Stop` and on `SubagentStop`.
  On a shell write (the forms of `WRITE_SHELL` in `comment_gate_scan.py`:
  a redirect, `tee`, `sed -i`, `perl -i`, `write_text`, `patch`, `cp`, `mv`
  and the rest) it finds the git root of the working folder and of each tier-1
  source path in the command, at most 6, less each root that
  `AGENTLESS_EROSION_SCAN_IGNORE` lists (absolute paths, `:`-separated, `~`
  expanded), and records each root for the session as an exclusive-create
  file under `agentless_scan/<sha256(session)>/repos/`. It then runs `lint`
  against the closest merge base of `main`, `develop` and `master` (local or
  `origin`, by the fewest commits ahead, with `HEAD` when there is none),
  with only the checks that are in `block` mode for that root, and exits 2
  with each finding the session has not seen, in the block layout of the
  erosion gate with each file named by its absolute path, then "This write
  skipped the Write/Edit gate. Fix these now." `comment_gate_scan.py` named a
  file by its root's folder name, which two repositories can share, and the
  Read and Edit tools take only an absolute path.
  A `Stop` or `SubagentStop` scans every recorded root and exits 2 with every
  finding still on disk, then "Fix these before you end the turn."; with
  `stop_hook_active` set it exits 0. A malformed payload, any internal error
  and a scan past the 5 s deadline exit 0 and go to
  `AGENTLESS_EROSION_SCAN_LOG`. `AGENTLESS_EROSION_GATE=off` turns it off.
  The deadline is 5 s, so the settings timeout is 15 s: `lint --since <merge
  base> --only comment_delta` on the largest local branch (athenaeum,
  `fix/audit-followups`, 246 changed files) took a median of 0.46 s and a
  maximum of 0.96 s over 5 runs of a release build at 1e67553, and 3 times
  the maximum is 2.9 s. `Hook::events` lists the events of a hook and
  `hook::entries` gives one row for each hook and event, so `hook status`
  names a row `erosion-scan (PostToolUse)`, `erosion-scan (Stop)` and
  `erosion-scan (SubagentStop)`. An install of the earlier seven hooks still
  reads as current for those seven. The hook states the shell-write table
  with `regex`, the one approved crate that `crates/hook` now uses. `git`
  gains `Git::closest_base`, and `LintForm::Revision` gains `limits`
  (`RevisionLimits`: at most 300 compared files in path order and 400,000
  bytes of a working-tree file, each skip a `not_checked` row), which the
  command line sets to none.

### Changed

- **Every hook record and mode line names `linter_delta`.** Each record's
  `modes` gains `"linter_delta": "advisory"` (or the `AGENTLESS_EROSION_GATE`
  value), its `checks` gains `linter_delta`, the advisory mode line ends
  `comment_delta block, linter_delta advisory.`, and each record of a Python
  edit that reached the verdict gains `linter_delta` under `off_by_config`,
  because no hook scenario repository has a ruff config. The `all_off`
  scenario and its two cache states turn `linter_delta` off too. The hook
  fixtures `modes.json` (44 cases), `classify.json` (17), `scenarios.json`
  and `states.json`, the goldens `hooks/erosion.write.{txt,stdout}` (cl100k
  156 to 161 and 133 to 138), the guide fixtures, and the fixtures that list
  the lint checks or the gated checks change for this and nothing else.
- **gate-report reads comment and linter keys through one path.**
  `Tracked::Comment` became `Tracked::Keyed` with the list it reads, so
  `comment_delta` and `linter_delta` share the parse and the acted-on rule.

- **`hook install` writes 10 entries, and the hook usage, the status note and the
  agent guide name `erosion-scan`.** `hook install` reports `added 10` on a
  fresh file (it was 7), `hook status` and the server's hook note count 10
  entries and label the three rows of `erosion-scan` by event, the `hook`
  usage ends "erosion, ledger-reset or erosion-scan", `contrib/hooks/
  settings-example.json` gains the `Bash` group under `PostToolUse` and the
  `Stop` and `SubagentStop` events, and the guide's project-defaults section
  gains one paragraph on the scan.

- **Every hook record and mode line names `comment_delta`.** Each record's
  `modes` gains `"comment_delta": "block"` (the built-in mode) and its
  `checks` gains `comment_delta`; the advisory mode line ends `clone_delta
  advisory, comment_delta block.`; each record of a Python, JavaScript,
  TypeScript, TSX or Rust edit gains `"observed": {..., "comment_keys":
  []}`; and a record of an edit in another tier-1 language gains
  `comment_delta` three times under `off_by_config`. The `erosion_gate` unknown-entry warning lists
  `comment_delta` among the gated checks, and the warning for a bad
  `AGENTLESS_EROSION_GATE` ends "so each check takes its built-in mode", not
  "so advisory applies". The hook fixtures `modes.json` (44 cases),
  `classify.json` (17), `scenarios.json` and `states.json`, the goldens
  `hooks/erosion.write.{txt,stdout}` (cl100k 152 to 156 and 129 to 133), and
  the fixtures that list the lint checks or the gated checks change for this
  and nothing else. The `all_off` scenario and its two cache states now turn
  `comment_delta` off too, so they still test the skip of a hook with every
  check off.

- **A blocked edit ends with a fix line, not the mode line.** When an
  erosion gate finding blocks, the text after the findings is "Change the
  code as each blocking finding says, then retry the edit." in place of
  "Erosion gate mode: ... Change it with the erosion_gate key in
  .agentless-mcp.json or the AGENTLESS_EROSION_GATE variable", so the
  block text no longer names the switch that turns the block off. Advisory
  text keeps the mode line. The block cases of the hook fixtures
  `classify.json` (6), `scenarios.json` (13) and `states.json` (26) change
  that last line and nothing else
  (docs/plans/2026-11-27_erosion-comment-and-lint-checks.md, D2).
- **Each gated check has a built-in mode.** A check takes the repository's
  `erosion_gate` entry, then `AGENTLESS_EROSION_GATE` when it is `advisory`
  or `block`, then its own built-in mode (`GatedCheck::built_in_mode`).
  `complexity_delta`, `contract_drift` and `clone_delta` keep `advisory`, so
  no check resolves to a different mode (plan D1).
- **The erosion-scan report names the write or the stop, and asks for an
  edit.** It starts with "Erosion gate findings after this shell write:" on
  `PostToolUse` and "Erosion gate findings before this stop:" on `Stop` and
  `SubagentStop`, not "Erosion gate blocked this edit:". Its fix line is "Edit
  each flagged file to delete the flagged text. Do not reword it." or "Edit
  each flagged file to change the code as each finding says.", with no retry:
  no edit was blocked, and a retry of the same write exits 0. The closing
  lines stay. The shared layout takes the header and the tail as inputs.
- **A `comment_delta` block prints only the rule lines of the rules that
  fired.** `run` and `banner` print the banner line, `suppress` the
  suppression line, and `private-doc` and `section` the docstring and section
  lines, then the instruction line. The gate's block for one 3-line comment
  drops from 133 to 57 cl100k tokens, and its fix tail from 106 to 30
  (`app::tokens::Cl100k` on the stderr of the installed build and of this
  tree).
- **The agent guide describes the scan and the `comment_delta` detail.** The
  scan reads each tier-1 file that changed since the merge base, up to 300,
  not only the files that a shell write changed. A `comment_delta` finding has
  `detail` `{rule, key}`, and `cycle_dodge` and `reuse_candidates` findings
  also have `detail`. The guide fixtures change for this text only.
- **In bash, `comment_delta` does not count the header comment run.** The
  comment run that starts on line 1, or on the line after a shebang, is the
  script's doc form. Every later run of 3 or more lines still counts.
- **`ChildRunner` and `SystemRunner` moved to their own module**
  (`crates/app/src/runner.rs`). This removes an import cycle between
  `env.rs` and `linter.rs`.

### Fixed

- **A deleted file takes no place under the scan's file limit, and a branch
  over the limit is degraded.** A branch that deleted `a000.py` to `a299.py`
  and added `z.py` with a 3-line comment exited 0 with the reason `clean`,
  because the 300 deletions filled the limit in path order. A run with
  `RevisionLimits` now drops each deleted file first, as the Python scan's
  `--diff-filter=d` did, so the scan reports `z.py:1`. A function that moved
  out of a deleted file reads as new in such a run. The new
  `LintCandidate.skipped_files` counts the files that the limit left out. The
  JSON leaves it out, since the coverage row states it. A scan that left out
  a file logs `degraded` with the count under the new `unchecked` key, and
  its report gains "The scan did not check N changed files: it compares at
  most 300 changed files in each repository."
- **The scan skips a repository whose own git config names a filter or a
  diff program.** `git diff --raw` hashes a stat-dirty file through
  `filter.<name>.clean`, so a shell write could run a program from
  `.git/config` while the log said `clean`. The new `Git::local_program_keys`
  (one `git config --show-scope --name-only -z --get-regexp` call, 5 s) lists
  each `filter.*`, `diff.*.textconv` and `diff.*.command` key of the local and
  worktree config, includes read. The scan skips a root that has one and logs
  it under the new `skipped` key with the reason `degraded`. The system and
  global config, such as git-lfs's filter, do not count. The change listing
  of the scan and of `lint --since` (`Git::changes`) also passes
  `--no-ext-diff` and `--no-textconv`, so no diff driver's program runs there
  if a key passes the list. A new test sets `core.fsmonitor` to a program in a
  repository's local config and proves that the listing never starts it,
  since the hardening prefix pins `core.fsmonitor=false` on every call.
- **A `>` inside quotes is no redirect.** The write test splits each line of
  the command with the quote-aware operator split of the read-card parser, so
  `rg 'fn x() -> Y' src` is no write and starts no scan. A line that does not
  split, such as one with an open quote, reads every `>` as before.
  `cmd >> /dev/null` is no longer a write.
- **A write after `cd` to another repository scans that repository.** The
  scan takes the folder of each `cd`, `pushd` and `git -C` in the command as a
  root, and reads a relative path after a `cd` or a `pushd` from its folder,
  so `cd /other/repo && cat > c.py <<'EOF'` marks and scans `/other/repo`, and
  a later Stop reaches it. The cap of 6 roots and
  `AGENTLESS_EROSION_SCAN_IGNORE` still apply. A folder that the shell
  expands (`$`, a backtick, a glob) is not read.
- **`linter_delta` no longer reads a large or special `pyproject.toml`.** It
  does not read a `pyproject.toml` that is over 1 MiB or is not a regular
  file. Such a file counts as no config.
- **`linter_delta` passes `--stdin-filename=<path>` as one word.** A path
  that starts with `-` is then not read as a ruff flag.
- **The scan does not check the work tree of a submodule.** A clean filter in
  a submodule's own config ran while the scan listed the changes of the
  superproject, and `Git::local_program_keys` reads only the config of the
  superproject. The scan never lints inside a submodule, so its listing now
  passes `--ignore-submodules=dirty` (the new field
  `RevisionLimits.submodules`, set to the new `git::Submodules::CommitsOnly`).
  Git then reads no file of a submodule's work tree. A submodule whose
  recorded commit changed still gives its `not_checked` row. `lint --since`
  sets no limits, so its output does not change: it still reports a dirty
  submodule as not checked. A test proves that the scan does not run a clean
  filter from a submodule's config, and that a plain `git diff` runs it. A
  second test proves that a run with no limits still gives the row of a dirty
  submodule, and that a run with `CommitsOnly` gives none.
- **The change listing never fetches a missing blob.** In a partial clone,
  the rename detection of `git diff -M` can fetch a missing blob, and so
  start the program that `remote.origin.uploadpack` names. `Git::changes` now
  runs with `GIT_NO_LAZY_FETCH=1`, as `merge-base`, `rev-list` and `cat-file`
  already do. A missing blob fails the listing: `lint --since` and the scan
  give their `not_checked` row, and a `trace` at a revision or `diff:<rev>`
  refuses with the git note. A test proves that the listing in a partial
  clone does not start the `uploadpack` program, and that a plain `git diff`
  starts it.

## 0.11.0rc2 -- 2026-11-27

Each cl100k count of the tool surface in this section uses one method:
tiktoken `cl100k_base`, `encode_ordinary`, over the compact JSON array of the
counted tools/list entries, each entry cut to its `name`, `description` and
`inputSchema`. The count of one tool is the count of an array of one entry.
Each byte count is of the served bytes.

### Added

- **`trace` lists what changed since a revision: `diff:<rev>`.** A target
  `diff:main` (MCP and CLI) gives a diff card (design DES2 section 4,
  docs/plans/2026-11-08_rev-and-diff-card.md): the base is `git merge-base
  <rev> HEAD`, as a pull request takes it, and the new side is the working
  tree with its untracked files. The card heads with `diff main: base
  <sha> (merge base with HEAD), <n> commits, against the working tree`,
  then `files:` with the counts by status (added, removed, changed,
  renamed) and 12 folders at 2 levels, each with its symbol counts `+a -r
  ~c`, then the `changed`, `added` and `removed` sections, 5 rows each,
  rows outside test paths first and the longest span first (`[id] @span
  (base @span)  kind`; a removed row gives its id and span at the base),
  and `moved` (`old_id @span -> [new_id] @span`), a body that moved to
  another file or name. The symbols pair as the pair checks pair their
  units, through the matcher that D1 made generic (`checks::pair_units`):
  a symbol's body key is the digest of its span text, each line trimmed,
  its name masked. `diff:<rev>:<path>` scopes the card to a file, which
  lists each row in line order, or to a folder, which rolls up below it;
  every changed file is still read, so a move across the scope's edge
  pairs. Data files (json, yaml, toml) count under `files`, and their keys
  are listed only under a scoped target. `more=tree` lists each changed
  file, `more=declares` each symbol row, both up to 500 rows, then `...
  n more`; any other `more` gets "more=callers does not apply to a diff
  card. Diff sections: tree, declares.". A call whose every target is a
  diff target reads no walk, no scan and no graph: `diff --raw -M`, `ls-files
  --others`, the base blobs 4 at a time, and a parse of each side through
  the tag cache. `rev` with a diff target is refused ("rev does not apply
  to a diff target. diff:main compares main with the working tree."), and
  so are `diff:` with no revision and a revision with no merge base;
  `Git::merge_base` and `Git::commits_since` are the new git reads. The
  trace description gains "diff:<rev> lists the symbols that the working
  tree added, removed, changed and moved since its merge base with
  <rev>." and the `target` text "a stable id or diff:<rev>": tools/list
  grows from 3,033 to 3,163 bytes and from 593 to 623 cl100k tokens
  (`trace` 332 to 362), as predicted before the build (+130 B / +30; the
  design measured +128 / +29 for "with rev", and "<rev>" names the target
  part, not the `rev` parameter). New goldens over a request history (the
  rev goldens' commit plus a renamed file, then working-tree edits, a moved
  function, an untracked test and an untracked data file):
  `trace/repo_py.diff` (text and JSON), `diff_tree`, `diff_declares`,
  `diff_file`, `diff_folder`, `diff_empty`, `diff_hidden` (13 folders and
  13 added functions past the caps) and `diff_no_section`, each written
  from the grammar before the first run and equal to it but for the two
  commit ids, with their counts in `crates/app/fixtures/read/tokens.json`;
  the door test replays each through the MCP tool and the CLI. The changed
  recorded values: the `trace` entry of
  `crates/app/fixtures/surface/surface.json`. Measured with the CLI
  (release build of 7be0eb7, `/usr/bin/time`, no tag cache) on this
  repository against main (2e8f807, 137 commits; design figure in
  brackets, at 09847ed over code suffixes only): the default card 2,703 B
  and 992 cl100k [2,550 B, 895] in 0.24-0.26 s and 62 MB [about 0.3 s];
  545 source files (data files included) in 20 folders, 352 changed, 2,141
  added, 336 removed and 15 moved symbols; `more=tree` 31,646 B and 10,472
  cl100k; `more=declares` stops at the 16,000-token ceiling (63,761 B).

- **`trace` reads a commit: `rev`.** A call with `rev` (MCP) or `--rev`
  (CLI), such as `rev=main`, answers each card as that commit holds the
  code (design DES2, docs/plans/2026-11-08_rev-and-diff-card.md). A stable
  id or a `path:line` with `more=body` or `more=history` reads one blob of
  its file and parses it; every other card scans the commit: `git ls-tree`
  lists its files, `git diff --raw -M` names the paths whose bytes on disk
  differ, those read as blobs and every other path from disk. The symbol
  card's last change runs `git log -L` at the commit, and the file card's
  `git log -1 <commit> -- <path>`. Git reads at a revision set
  `GIT_NO_LAZY_FETCH=1`, so a partial clone never fetches, and nothing is
  written: a test proves that `agentless.db` stays byte-equal. The receipt
  names the revision after `head` (`rev: main 2e8f8074`), each `(more=...)`
  hint repeats it (`(more=callers, rev=main)`), the JSON carries
  `"rev": {"name", "commit"}`, and the misses name the commit: a path that
  the commit lacks and the working tree holds answers "no file <path> at
  main (2e8f8074). It is in the working tree: trace it with no rev.". A
  `rev` that holds `:` or starts with `-` is refused before git runs, and an
  unknown one names git's note, with "The clone is shallow: ..." in a
  shallow clone. A server keeps the state of a revision beside the working
  tree's, keyed by root and commit; the retention bound (2) counts states,
  and a revision's first scan shares the working tree's facts of each
  unchanged file. tools/list grows from 2,858 to 3,033 bytes and from 551
  to 593 cl100k tokens (`trace` 290 to 332), as predicted from the design's
  +172 B / +40 before the build; the test
  `tools_list_has_the_bytes_and_the_cl100k_count_that_the_changelog_states`
  pins both. New goldens: `trace/repo_py.rev_body`, `rev_history`,
  `rev_symbol` (text and JSON), `rev_file`, `rev_folder`,
  `rev_absent_path` and `rev_absent_symbol`, over a request history (a tag
  on the fixture commit, one later commit, an edited and an untracked
  file), with their counts in `crates/app/fixtures/read/tokens.json`. The
  changed recorded value is the `trace` entry of
  `crates/app/fixtures/surface/surface.json`. Measured with the CLI
  (`/usr/bin/time`, 3 runs, warm HEAD cache, `--no-auto-warm`; design
  estimate in brackets): on this repository at 09847ed with `rev=main`
  (2e8f807), a symbol card 0.42-0.43 s and 163-165 MB [0.4 s] against
  0.33-0.34 s at HEAD, and `more=body` 0.05-0.06 s and 14 MB [0.06 s]; on
  the druid case (main d41e8c2f, 3,375 files changed), a symbol card
  4.31-4.42 s and 1.09 GB [4.6 s] against 3.54-3.70 s at HEAD, and
  `more=body` 0.16-0.17 s [0.23 s].

- **`trace` reads a range of lines: `path:start-end`.** A target `path:A-B`
  (1-based and inclusive) of a file in the walk gives a range card: the
  header `path  A-B of N lines`, the numbered lines in the gutter of
  `more=body`, and `symbols: n` with the id, span and kind of each symbol
  whose span holds a shown line (16 at most, then `... n more`). The card
  shows at most 200 lines; a longer range ends with "... 200 of T lines
  shown: trace path:A2-B2 for the next n lines.", which names the next range.
  An end past the last line stops at the last line. A start past it answers
  "no lines A-B in path: the file has N lines.", a start of 0 or after the
  end answers "path:A-B is not a line range: ...", and a binary file answers
  "path is a binary file: ...", each as an ordinary answer. In the JSON the
  card is `"answer": "range"`, with `text` as `{line, text}` rows, `next`,
  `symbols` and `symbols_total`. The `trace` description and its `target`
  description name the form: tools/list grows from 2,744 to 2,858 bytes and
  from 524 to 551 cl100k tokens (`trace` 263 to 290), which the test
  `tools_list_has_the_bytes_and_the_cl100k_count_that_the_changelog_states`
  pins. New goldens: `trace/repo_py.range` (text and JSON),
  `trace/repo_py.range_past_end` and `trace/repo_py.range_reversed`, with
  their counts in `crates/app/fixtures/read/tokens.json`. The changed recorded
  value is the `trace` entry of `crates/app/fixtures/surface/surface.json`.

- **`lint` gains `reuse_candidates`, an opt-in advisory check for a function
  that the change adds whose action names are mostly those of an existing
  function.** The action names of a function are the names it calls and the
  fields it reads (docs/plans/2026-11-08_duplicate-logic.md, sections 6 and
  8, R1 and R2). The index now stores them per function in the tag cache:
  FACTS_VERSION 13 to 14, so every stored index is rebuilt once. A row needs
  an IDF-weighted Jaccard score of 0.3 or more over the names that at most 5%
  of functions use, 3 or more names on each side, the same language, no
  protocol method or test code on either side, and no call between the two
  functions at a binding tier; each added function gives at most 2 rows. On
  held-out labels of tokio and sympy (R3,
  docs/analysis/2026-11-08_reuse-measurement.md), 14 of 113 card rows were
  duplicates (12.4%, Wilson 7.5-19.7%): both bars failed, so the check stays
  opt-in at review and no card or hook shows its rows. Only `--only
  reuse_candidates` runs it, in `--since` and in `--path`. `--since` resolves
  the calls on the whole symbol graph of its scan; `--path` reads the tag
  cache only and resolves them on a graph of the edited file, the rows' files
  and the `Cargo.toml` files, so it misses a call through a re-export in
  another file. On planted pairs (`tests/characterization/fixtures/reuse_rust`
  and `reuse_py`) it finds 10 of 10 per language (3 renamed copies, 3 edited
  copies, 4 re-implementations) and gives no row on 9 negatives each,
  including a caller that reaches the original through a re-export
  (goldens `lint/reuse_rust.lint.json` and `lint/reuse_py.lint.json`).
  `capabilities` lists it with the input `pairs+names`. The changed recorded
  values add its name where a list or a refusal names every check, and its
  capabilities row: `crates/app/fixtures/registry.json`,
  `crates/app/fixtures/capabilities.json`, `crates/app/fixtures/write/lint.json`,
  `crates/cli/fixtures/scenarios.json` and `crates/cli/fixtures/parser.json`
  (28 `lint --help` cases, rewrapped); the guide's lint section changes
  `crates/app/fixtures/guide/guide.json` and
  `crates/cli/fixtures/read/scenarios.json`.

- **`agentless-mcp hook prompt-map`, a `UserPromptSubmit` hook that names
  the files that the map ranks first for the first prompt of a session.**
  The hook is opt-in: it runs only when the Claude Code settings hold a
  `UserPromptSubmit` entry for it (`contrib/hooks/settings-example.json` has
  one, with `"timeout": 15`). On the first prompt that names files or symbols
  of the repository (the paths that are files, then backticked names, then
  CamelCase and snake_case words of 4 or more characters, at most 12), it runs
  `map` on those names at file granularity, in its own process, under a
  5-second deadline. Then it adds one sentence of context: "Repository map
  (agentless-mcp): for NAMES in this task, the files that rank first are
  FILES." The sentence names the first 4 names that the map resolved and the
  first 2 files, in at most 768 bytes. The hook speaks at most once per
  session (a marker in `$TMPDIR/agentless_prompt_map/`, with the search gate's
  trust rule), always exits 0, never writes stderr, and appends one line per
  run to `AGENTLESS_GATE_LOG`. The `hook` usage line names the four hooks and
  moves into the prompts data. Design: section D.2 of the PH2 screen.
  Measured with the Python prototype of this hook on build 81d5a7e, on H240
  (240 SWE-Explore-Bench tasks outside flat60, two sessions per task and arm
  in one interleaved window, Claude Code 2.1.318, Sonnet): weighted core
  coverage of the top 10 regions +0.0119 [+0.0043, +0.0199] (0.1186 to
  0.1305, +10.0%), the placebo arm -0.0009 [-0.0068, +0.0053], and context
  tokens per session -5.9% (record:
  docs/analysis/runs/2026-11-05_irp-interleaved-ph2c/result.md). This build
  against the prototype, both on this build's map, on 300 synthetic first
  prompts (H240 and flat60, one new session each): the same event, reason and
  text on 297. One task (apache__druid-16875) passes the deadline in both. On
  2 tasks (rubocop__rubocop-13362 and -13503) this build names 2 files where
  the prototype names 1. The cause is in the prototype: it reads `map --json`,
  and when the seed `RuboCop` resolves to more than 840 files, the 16,000-token
  output ceiling cuts `files` to 1. The prototype with build 81d5a7e gives the
  logged result of the IRP run in 479 of its 480 sessions (the other is a
  deadline). Against that measured build, the logged result changes on 20 of
  the 300 tasks and the shown sentence on 12 (10 of them in H240): the Python
  import fixes (#74) change the second file or the order of the two files on
  17 Python tasks, and the Rust scope analysis (#70) changes the second file
  on 1 Rust task. The map of 2 Java tasks now ends in 4.5 to 4.9 s, under the
  deadline, from the #70 build on. Latency of the hook over the 300 first
  prompts (warm page cache): median 0.259 s, p95 1.071 s, max 5.049 s, 1
  deadline. The hook's seeds equal the prototype's on 30,000 of 30,000 random
  prompts.

- **`lint` gains `cycle_dodge`, an advisory check for an import that a
  function body hides from an import cycle.** It reports an import in a
  Python function body when the file that it imports imports the importing
  file back through imports that run at load, and the change made it so:
  the change moved the import from module level into the function, added
  it, or gave an import that was there before a new chain back. Such an
  import defers the cycle and does not break it (design in
  docs/plans/2026-11-05_cycle-dodge-check.md). It reads Python files
  outside test and fixture paths. An import in a function body or under
  `if TYPE_CHECKING:` is not part of a chain. Only `lint --since REV --only
  cycle_dodge` runs it: the other forms refuse it by name, and it is not in
  any default selection. `capabilities` lists it with the input
  `pairs+graph`. A new fact, `Import.runs`, tells when a Python import
  runs: `load`, `call` (in a function body) or `type_only` (under `if
  TYPE_CHECKING:`). The facts version goes from 11 to 12, so every tag
  cache indexes again once. Measured, planted pairs
  (`tests/characterization/fixtures/cycle_dodge_py`): 5 of 5 positives found
  (a moved import, a new chain of 3 files, a chain through a package
  `__init__.py`, a relative import in a method, and a new chain back to an
  old import) and no row on the 6 negatives. Measured on real code (14
  Python snapshots of the bench, each taken as new, 1,638 rows; 60 sampled
  rows with blind labels from two agent readers, 2026-11-05): 10 of the 60
  are false alarms (17%, Wilson 95% 9% to 28%), so it meets
  the bar for an advisory check and not the bar for a blocking one. Each
  false alarm comes from one of three resolver faults: a block under an
  aliased `TYPE_CHECKING` (`if t.TYPE_CHECKING:`) counts as code that runs
  at load, a standard-library module resolves to a project file of the same
  name, and `from P import N` resolves to `P/__init__.py` when N is a
  submodule that it does not bind. Of the 83 local imports that a comment
  marks as circular, it reports 59 (71%); 13 of the 24 misses are in test
  paths, which it does not read (record:
  docs/analysis/2026-11-05_cycle-dodge-measurement.md).

- **`lint` gains `callee_overlap`, an advisory check for a function that a
  change writes again.** It reports a function that the change adds, or
  rewrites, when it calls at least 80% of the three or more callees of an
  existing function and does not spell that function's name (the RepoReuse
  rule; design in docs/plans/2026-11-02_callee-overlap-duplicate-check.md). A
  callee counts only at the same-file or resolved-via-import tier, and never
  when it is test code or its name is in the language's new `callee_stoplist`
  (`clone`, `into`, `len`, `new`, `push`, `unwrap`). It reads Rust and Python
  outside test and fixture paths, and leaves out Rust trait-impl methods,
  Python dunders and Rust test code. An existing function that five or more
  other functions also match is skipped, and each function gets at most three
  rows. Only `lint --since REV --only callee_overlap` runs it: `--path`,
  `--candidates` and `--diff` refuse it by name, it is not in any default
  selection, and the hook and `erosion_gate` do not take it. `capabilities`
  lists it with the input `pairs+graph`. The JSON `detail` names the existing
  function, the family count, and each callee with the tier of both edges.
  Measured, planted pairs (`tests/characterization/fixtures/callee_overlap_rust`
  and `_py`): 10 of 10 found per language (3 renamed copies, 3 edited copies,
  4 re-implementations; 3 in one file, 7 across files) and no row on the 8
  negatives of each. Measured with the release build of 66a3107 (this work
  before its rebase onto 34adcc9; its rebased copy is e021cb8) on a scratch
  clone of this repository, 3 runs each, no tag cache: `--since HEAD~5` takes
  0.67-0.70 s and `--since HEAD~50` 0.80 s, against 0.36 s and 0.26 s for
  `--only clone_delta`, and peaks at 382-464 MB of memory against 104-172 MB.
  On copies of two Loc-Bench checkouts with one added function, aiohttp (144
  Python files) takes 0.08 s and checkov (4,495) 0.81 s. Measured on real
  changes (36 merged pull requests and 4 whole-repository snapshots, blind
  labels from two agent readers, 2026-11-04): 14 of the first 20 findings are
  false positives (70%, Wilson 95% 48-86%), so stop rule S1 ended the
  measurement and the check stays opt-in. All 60 findings, read for a ranking
  test: 47 false positives (78%). When every shared callee is in the same
  file, 6 or 7 of 13 findings are duplicates. Most false positives are sibling
  functions that use the same helpers for another job. The other cause is the
  Rust reference index, which binds a parameter, a field or `std::mem::drop`
  to a function of the same name (record:
  docs/analysis/2026-11-04_callee-overlap-measurement.md). The facts
  version goes from 9 to 10, because each symbol now carries a `protocol` and a
  `test` mark: every tag cache indexes again once.

- **`find-symbol` lists the code files that use a name and do not declare
  it.** After the cards, the data entries and the notes, a `usage:` block
  lists the code files that spell the query's name as a whole word and
  declare no symbol with that name in its case. The search reads the text
  that the scan of `find-symbol` already holds, so a name in a call, an
  import, a comment or a string counts. It does not read data files. A
  qualified query `Owner.name` keeps the files that also spell `Owner`. The
  files nearest to a declaring file come first: the fewest directory steps,
  then the most lines that spell the name, then the path. With no declaring
  file, the most lines come first. The block lists 10 files, each with its
  first line and its count of lines, and counts the rest. It comes with a
  kind filter too, and when no symbol matches. Then the first line says that
  no symbol is declared and does not send the reader to grep. A query that
  is not a name, or names joined by `.` or `::`, gets no block. The JSON
  answer gains a `usage` member, left out when no file spells the name. The
  `symbols` description gains "then the files that use the name and do not
  declare it": its tools/list entry grows from 2,444 to 2,500 bytes and from
  477 to 490 cl100k tokens. Measured with the release binaries of f6105a2 and
  of this change over the 676 `find` calls that the forced and hooked
  benchmark arms recorded: 465 answers gain a block, and the text answers
  grow by 19.3% in cl100k tokens (median 71, p90 178, max 294 for an answer
  that grows). At the cap of 10, the blocks list 30 of the 66 gold files that
  the arms missed at a usage site, 42 of the 161 gold files that a find call
  missed, and 199 of the 1,504 gold files that the arms did not name. The
  warm-cache wall time of `find-symbol` on four snapshots of 2,032 to 5,102
  files stays within 6 ms of the base (10 runs each, median). For a qualified
  query, the line that counts the files not listed names the owner too, as
  the head does: "108 more files spell 'get' and 'SdkConfig' and are not
  listed." Before this fix, the line named only the name.

### Removed

- **The Python build leaves the repository.** The tag `v0.11.0rc1` holds its
  last copy. `src/agentless_mcp/`, `tests/unit/`, the Python modules of
  `tests/characterization/`, the hook scripts in `contrib/hooks/`, and the
  fixture generators, `syntax_tables.py`, `fixture_files.py` and
  `surface_dump.py` in `scripts/` are deleted. The fixtures and goldens stay
  as data that the Rust tests read. `contrib/hooks/settings-example.json`
  calls the `agentless-mcp hook` commands.

### Changed

- **The receipt is shorter: `// agentless-mcp receipt`, no JSON `notice`,
  and short cache states.** The marker went on with `(repository data
  below)`, and a JSON answer carried the same words twice, as `notice` in
  the receipt object and at the top level. The line after the receipt says
  nothing new: everything after the receipt lines is repository content, as
  the agent guide states, and the textsafe escape that stops a forged marker
  keys on `// agentless-mcp receipt` and stays as it is. The long cache
  states become tokens that keep the cache generation: `g:<g> stale,
  refreshing` in place of `g:<g> generation mismatch (repo g:<r>); changed
  files parse live; a background refresh is in progress`, `g:<g> stale, run
  agentless-mcp index --repo <root>` in place of the same mismatch with
  `...; run agentless-mcp index --repo <root> for performance`, and
  `none (refreshing)` in place of `none (a background refresh is in
  progress)`; the agent guide says what each token means. Measured with
  tiktoken `cl100k_base`: 5 tokens fewer on each text answer, 18 on each
  JSON answer, and 20 (refreshing) or 17 (stale) fewer while the cache is
  stale. No consumer reads the removed words: a grep of the bench harness
  (swe-explore-bench) finds them only in recorded transcripts, and
  `scripts/surface_cmp.py` matches the `// agentless-mcp receipt` prefix.
  The 118 goldens that hold a receipt change by one mechanical edit each
  (95 text goldens lose the words from line 1, 23 JSON goldens lose the two
  `notice` lines), with their counts in
  `crates/app/fixtures/read/tokens.json` (-5 and -18). The changed recorded
  values: the receipt text in 12 fixture files (cli scenarios, render
  envelope and capabilities, store receipts and cases, the guide copies)
  and, in `crates/render/fixtures/envelope.json`, `read/envelope.json` and
  `capabilities.json`, 27 ceiling cases whose cut point moves with the
  shorter receipt: a text cut keeps 3 more 8-character lines (the marker is
  24 characters shorter), an over-ceiling count is 19 tokens lower (the two
  `notice` members), and a trimmed list keeps one more item.

- **`lint --help` says what `reuse_candidates` reads.** The `--only` text
  named the check but described the reads of the other pair checks only. It
  now adds: "reuse_candidates reads the action names of every function from
  the tag cache, and only --only runs it, in --since and --path." The changed
  recorded values are the 14 `lint --help` cases of
  `crates/cli/fixtures/parser.json`, each rewrapped in its `--only` text.

- **CLI JSON contract: a whole payload over the token ceiling carries
  `over_ceiling`, not `truncated`.** A `--json` answer over the ceiling whose
  items were all kept (one oversized item, an empty list, or a payload with no
  list to trim) said `"truncated": {...}`, so a consumer that checks
  `truncated` for completeness read a complete report as cut: `lint --since
  2e8f807 --json` on this repository gave `"truncated"` with `"shown": 1,
  "total": 1` (review D1). That object is now `"over_ceiling"`, with the same
  fields; `truncated` stays for an answer whose ceiling dropped items. The
  changed recorded values are the key of 16 expected documents: 2 in
  `crates/render/fixtures/envelope.json` and 14 in
  `crates/render/fixtures/read/envelope.json`.

- **`refs --shared-callers` counts no parameter or local as a caller, and says
  when no bound caller shares a row.** A site that scope analysis binds to a
  parameter or a local of the target's name spells another binding, so it no
  longer makes its function a caller. On this repository,
  `refs --shared-callers rs:crates/mcp/src/hooks.rs::parsed` ranked three
  `Parsed` types first through 75 functions with a `parsed` parameter; it now
  ranks the other `parsed` functions, `crates/hook/src/install.rs::parsed`
  second (a tie of three at score 1.440). When no caller at a binding tier
  references a ranked symbol, the text adds "no caller of T at a binding tier
  shares a symbol: each row ranks through name-only callers." The changed
  recorded value is that line in the `refs_shared_tests_repo` scenario of
  `crates/cli/fixtures/read_symbols/scenarios.json`.

- **A Rust import of names that its target only re-exports is a cycle edge to
  the files that define them.** A child module's `use crate::X` against a
  crate root's `pub use child::X` made an import edge to `lib.rs`, so nearly
  every module of a crate sat in one import cycle through its root. For the
  import cycles only, a Rust import that takes from a module file only names
  that the file itself imports now counts as an import of the files that
  define those names (up to 4 re-export hops); an import of the module, a
  glob, a name that the file defines, or a leaf that binds no name keeps its
  target. The import edges, the imports and importers sections and every
  other language are unchanged. `trace` file cards, `more=cycles`, the
  `cycles` view and the lint cycle checks read the same cycles (a kept graph
  already builds again when a Rust `use` or `mod` item changes). Measured on
  this repository with the debug build of this change (`cycles --json`): 22
  Rust cycles holding 225 files before, 24 holding 144 after; 81 Rust file
  cards lose their cycle line and none gains one. The 64-file cycle of
  `crates/app` through `lib.rs` splits into the parent-child cycles that
  remain, such as `crates/app/src/search.rs -> crates/app/src/search/files.rs`.
  No golden or recorded fixture holds a Rust cycle, so none changes.

- **`more=body` asked of a file card names the calls that give lines.** The
  answer "more=body does not apply to a file card. File sections: ..." now
  goes on: "Read reads a file, trace path:start-end gives its numbered lines,
  and a symbol id with more=body gives the body of one symbol." Another
  section asked of a file card keeps its answer. New golden
  `trace/repo_py.no_body_file`, with its count in
  `crates/app/fixtures/read/tokens.json`.

- **`search` says when its glob selects no file, reads CRLF lines, and shows
  no context of a match that it leaves out.** A `files` glob that selects no
  file (inside `path`, when the request gives one) now answers "search /P/
  files=G: no file matches the glob. A glob matches the path from the root.
  Start it with **/ to match at any depth." (or "search files=G: ..."
  without a pattern), where it said "0 matches in 0 files searched." or "0
  files"; the CLI JSON gives `"answer": "no_file"`. A line of a CRLF file is
  matched and shown without its "\r", so `2$` matches `hit = 2\r\n`. When
  the limit cuts a file and `context` is above 0, the file shows its lines
  through the last shown match and the context after it, and no longer the
  leading context of a match that it left out. The read keeps the lines and
  the text of a file only while the limit can still show one of its match
  lines, and the enclosing symbols come from that text, so each shown file is
  read once. New goldens: `search/repo_nested.no_file` (text and JSON) and
  `search/repo_nested.listing_no_file`, with their counts in
  `crates/app/fixtures/read/tokens.json`.

- **The `near_duplicates` message says what the check matches.** It said
  that the body "normalises to the same token stream" as an existing one, but
  the check compares the body as written, with comments and indentation left
  out, so a renamed local stops it. It now reads "is the same as the body of N
  existing definition(s) token for token, with comments and indentation left
  out", and so does the guide's table row. The changed recorded values: 6 in
  `crates/patchcheck/fixtures/lint.json`, 3 in
  `crates/app/fixtures/write/lint.json`, and the guide row in
  `crates/app/fixtures/guide/guide.json` and
  `crates/cli/fixtures/read/scenarios.json`.

- **The default symbol card of `trace` no longer shows `similar`.** The
  symbols that share callers with the target are a list of co-used names, not
  of duplicates: 0 of 15 sampled function rows of the default card are
  duplicates (Wilson 95% 0-20.4%; docs/plans/2026-11-08_duplicate-logic.md,
  section 3). `more=similar` still lists them in full, and the default card no
  longer ranks shared callers. The `trace` description no longer promises
  similar functions on the card and says that `more=similar` lists the
  symbols that share callers with the target: tools/list grows from 2,696 to
  2,744 bytes, and from 514 to 524 cl100k tokens (`trace` 253 to 263). The
  changed goldens are the 6 default symbol cards in text and the 2 in JSON of
  `goldens/trace`, which lose their `similar` section, and their counts in
  `crates/app/fixtures/read/tokens.json`. Measured on the TPF answer set with
  the release builds of d7ee18f and of this change: of 1,192 CLI answers, 241
  differ, 239 of them only by the removed section. The other 2
  (sympy__sympy-24562, `trace` of the entry and of the entry targets) also
  lose the over-ceiling note: without its 267 KB `similar` section the card
  fits in the 16,000-token ceiling, so the two-target answer now shows its
  second card. Of 894 MCP answers, 332 differ, each only by the removed
  section. `explain` and `refs`: 596 of 596 are equal.

- **The refusal of a trace target count names the limit of 1 to 8 targets.**
  Through MCP, a `target` that is not a string or a list of 1 to 8 strings is
  refused with "target is VALUE, but must be a string or a list of 1 to 8
  strings." (before: "a string or a list of strings."). The CLI `trace` and
  the hooks that trace in their own process refuse 0 or 9 or more targets
  with "target holds 9 targets, but trace takes 1 to 8 targets." (before:
  "target takes a value from 1 through 8, got 9"). The changed expected
  values: the 8 `target` coercion cases and the 3 `target` refusals of
  `crates/mcp/src/validate/tests.rs`, with one new case for `[]`; the 0 and
  9 target refusals of `crates/app/src/trace/tests.rs`; the
  `accepts_text_or_texts` row of `crates/prompts/fixtures/render.json`. No
  golden changes.
- **Rust has scope analysis: a parameter, a local or a member name is no
  reference.** A Rust pattern binding (a function or closure parameter, `let`,
  `if let`, `while let`, a match arm, `for`) and each use of it in scope are no
  longer references, as in Python, so `refs` lists them at the
  name-only-ambiguous tier and no edge comes from them. A field name, a method
  name of `x.f()`, and the last segment of a type path (`T::f`, `Self::f`,
  `Enum::Variant`) bind nothing, as a Python attribute does. The name of an
  item that is not a symbol (an enum variant, a `mod` name, a nested `fn`, a
  `const` in a body, a trait method signature, an associated type) is a
  declaration: it binds nothing, and a line that only declares leaves `refs`.
  A bare name binds only a definition that is not a method, at every tier.
  `capabilities` lists rust under scope analysis, and a Rust refs group is no
  longer marked "locals not checked". FACTS_VERSION 10 to 11: every stored
  index is rebuilt once. Measured with the release builds of 81d5a7e and of
  this change (a4207bd) and a dump hook that is not in the build
  (docs/analysis/2026-11-04_rust-scope-analysis-measurement.md): binding-tier
  Rust sites 44,282 -> 38,897 on this repository, 8,905 -> 6,708 on
  ripgrep-2576 and 15,996 -> 13,211 on tokio-6752; none gained, and none moved
  between the two binding tiers. The removed sites are parameters and locals
  (3,342, 541, 668), member names and type-path tails (1,927, 1,556, 1,856),
  declarations (73, 35, 72) and bare names whose candidates were methods (43,
  65, 189). The Loc-Bench retrieval tier changes 3 of 150 seeded and 7 of 150
  no-seed lists, all in instances whose checkout holds Rust files; recall@10
  is equal in 150 of 150 instances of each arm, and the one moved metric is
  no-seed MAP, -0.000037 (paired bootstrap 95% interval -0.000110 to 0). In
  the surface diff over the Loc-Bench checkouts, 6 of 1,206 answers change,
  all in 3 checkouts with Rust files; over 124 targets in the 3 Rust trees, no
  refs or explain row gains a binding tier, refs `total` falls only by the
  lines that only declare, and the explain fan-in of 26 of 27 Rust methods
  falls. The cost: a call through `self` or the owner type that bound only
  through `mod tests { use super::*; }` loses its edge (18 of 97 such member
  rows in the Rust-tree refs answers, 2 of 2 in Loc-Bench); binding by owner
  is a separate change.

- **The search gate's deny text is shorter.** A screen on 2026-11-03 ran it in
  one SWE-Explore-Bench arm, `claude_code_agentless_hooked_c8a_o1`: the hooked
  arm on the 60 instances of flat60 (Sonnet, n = 60 sessions). In 33 requests
  the gate denied every tool call, and 33 of the 33 next requests held a
  localizing call (32 `orient` map, 1 `symbols` find). The deny result as the
  agent receives it is 96 cl100k tokens and 376 bytes, against 162 and 689
  for the text of 5d4f81b in the screen's base arms. That full tool result
  holds Claude Code's prefix, which names the hook command by its path, so
  its size differs by install. A screen of 60 instances cannot show a change
  in context. The text is now
  "Structural pass first: no agentless call has localized this session yet.
  Call mcp__agentless__orient with operation="map" and focus seeds from the
  task (file paths or symbol names). Broad Grep, Glob and shell search unlock
  after that call. A Grep of one existing file runs now." It is 278 bytes and
  64 cl100k tokens. The text of 5d4f81b is 589 bytes and 131 cl100k tokens
  (tiktoken `cl100k_base`, `encode`). The gate denies and allows the same
  calls, and its log lines do not change: a replay of the 581 Grep and Glob
  calls and the 623 agentless calls of the 300 conf2 hooked sessions through
  the gate hooks of 5d4f81b and of this build gives the same exit code for
  each call, 173 denials with the new text, and the same log lines. The
  deny-cost design (DENYD, option O1) derives a saving of 0.7% of the hooked
  arm's context from the shorter text. The 97 deny steps of the recorded
  reference cases in crates/hook/fixtures/gate/ (failures.json 4, mark.json 7,
  records.json 6, shapes.json 52, tests.json 28) expect the new text. No other
  field of those cases changes.

- **`capabilities` lists the walk's byte bound and says what it counts.** The
  caps gain `max_walk_bytes = 200000000` after `max_walk_files`, and the text
  report, over MCP and the CLI, ends the caps with "note: max_walk_bytes
  counts only the files that a scan reads, each with a suffix from the
  extensions list and at most max_file_bytes bytes". The JSON report gains the
  key `max_walk_bytes` in `caps`. The guide's capabilities bullet names the
  byte bound, so its "every bound" is true. The expected reports change in
  `crates/app/fixtures/capabilities.json` (6 rows),
  `crates/render/fixtures/capabilities.json` (8 text rows),
  `crates/cli/fixtures/scenarios.json` (`capabilities_text`,
  `capabilities_json`, `capabilities_outside_git`) and
  `crates/mcp/fixtures/calls.json` (7 capabilities answers).

- **A walk refusal names only what its caller can do.** The refusal texts said
  "point the call at a subdirectory or raise the byte bound" (or "the file
  bound"). No flag, argument or config key raises a bound, and orient over MCP
  takes no path. Each walk refusal now states the bound and the root, and each
  surface adds the controls that it has. The CLI adds "No flag changes a walk
  bound. Set `--repo` to a subdirectory, and the walk covers only that
  subtree." The MCP server adds "No argument changes a walk bound. read dir
  walks only the directory that its path names. symbols overview, expand and
  locate, read slice and history do not walk the root." The byte refusal says
  what it counts: "walk refused: the files that a scan reads under /srv/app
  hold more than 200000000 bytes". The two walks give one depth text,
  "directory depth". A lint finding that holds a walk refusal (`clone_delta`'s
  "could not list the repository files") holds the bound and the root only.
  The texts move into `crates/prompts/data` as 8 new templates. The expected
  texts change in `crates/io/fixtures/walk.json` (3 rows),
  `crates/git/fixtures/walk.json` (3 rows),
  `crates/app/fixtures/generation.json` (`walk_refused_after_warnings`),
  `crates/cli/fixtures/scenarios.json` (`since_walk_refused_after_a_warning`)
  and the git walk tests.

- **A test companion whose name points at a listed file comes first.** The
  map's section "tests exercising the files above" ranked its rows by flood
  depth, then by the targets covered, the weight and the path. Now a test
  whose file name points at a seed or a listed file comes before them. The
  rule removes the last extension, then one affix: the prefix `test_`, or one
  suffix of `_test`, `_tests`, `_spec`, `.test`, `.spec`, `-test`, `-spec`,
  `Test`, `Tests`, `Spec` and `_unittest`. The rest must equal the stem of a
  seed or a listed file: `test_pricing.py` for `pricing.py`, `os_test.go` for
  `os.go`. The rule reads the file name only, so `test_utils.py` points at
  every listed `utils.py`. It adds no test that the two-hop walk did not
  reach, and the cap stays at five rows. It changes no ranked file: the
  Loc-Bench retrieval tier keeps 150 of 150 ranked lists, seeded and no-seed.
  Measured over the 363 `orient(map)` calls of the conf2 hooked and forced
  benchmark arms, replayed through the CLI of c2daf41 and of this change: the
  ranked files change in 0 calls and the companion rows in 240, and the rows
  stay 1,708. The gold tests (`read_core_files`) in companion rows go from 72
  to 98 in the hooked arm and from 20 to 33 in the forced arm, 92 to 130 in
  all: 54 gained and 16 lost. The sessions that see a gold test in a
  companion row go from 79 to 114. Per call, the paired gain is +0.090
  [+0.042, +0.142] hooked and +0.188 [+0.058, +0.319] forced. In each loss, a
  name-matched test took the place of a gold test that matched no listed
  file, such as Django's `tests/validators/tests.py`. One case of
  `crates/app/fixtures/read/companions.json` changes: in `repo_py_tests`
  with the focus `cli.py` and `inventory` and `--max-files 2`,
  `tests/test_cli.py` moves above `tests/test_pricing.py`. The guide's
  companion paragraph gives the new order.

- **The structure views move to the new tool `graph`, and three tools load
  on request.** This change breaks MCP callers:
  - `graph` holds `communities`, `cycles`, `health`, `diagram` and `path`.
    The `operation` enum of `orient` is `["map"]`, and `orient` keeps the
    parameters of the map only. A call of a moved operation on `orient` is
    refused with the name of the new tool: "operation is \"cycles\", but must
    be map. Call the tool graph with operation cycles." A call that gives
    `orient` a parameter of `graph` is refused as an unknown name, whatever
    its value. A choice of one name is written as the name alone.
  - `no_cache` leaves the MCP surface. No schema lists it, and a call that
    gives it is refused. The CLI keeps `--no-cache`.
  - The schemas list `repo_root` only when the server has more than one
    distinct `--root` or a `--roots-from` file. Every tool still accepts it.
  - `capabilities` loses the `anthropic/alwaysLoad` hint. A client that
    defers tool schemas now loads it, `history` and `graph` on request.
    `orient`, `symbols`, `read` and `find_referencing_symbols` keep the hint.
  - `find_referencing_symbols` keeps the hint because no agent called it
    while its schema was deferred. A first build of this change removed the
    hint. In the forced benchmark arm on 300 tasks, with Claude Code tool
    search on (build ef6a1a2), no session called the tool. With every schema
    loaded (build ea6ed16, tool search off), 31 sessions called it 38 times.
    Four sessions fetched its schema with ToolSearch and did not call it. The
    two runs also differ in build and in time window. The design set the rule
    before the run: restore the hint if the sessions that call the tool fall
    by half.
  - The `graph` description and the guide's `path` section say that the
    chain ignores edge direction, so it is not a call path.
  - Measured with the release binaries of edea4a4 and of the build that
    keeps the hint on `find_referencing_symbols`, one `--root`. The bytes are
    the compact tools/list entries. The always-loaded set goes from 5
    tools, 9,565 bytes and 1,851 tokens to 4 tools, 6,953 bytes and 1,350
    tokens. The deferred set goes from 1 tool, 926 bytes and 165 tokens to 3
    tools, 3,574 bytes and 654 tokens. The tools/list answer line goes from
    10,534 to 10,570 bytes. The later figures include the growth that the
    `refs` exit-code entry and the language-family entry below add. With two
    roots, the line is 11,787 bytes, the always-loaded set is 7,649 bytes and
    1,502 tokens, and the deferred set is 4,095 bytes and 767 tokens.
  - The release binaries of edea4a4 and of the first build of this change
    answered the same 56 calls over this repository at 8d0dbba
    and the snapshot psf__requests-2931: 30 answers are the same, 12 moved
    operations give the same body on `graph` as on `orient` at the base, 12
    calls of a moved operation on `orient` get the refusal above, and 2
    calls that give `no_cache` are refused.
  - An MCP client that lists the tools one by one must allow
    `mcp__agentless__graph`. A prompt that calls `orient` with a moved
    operation must call `graph`.

- **A `refs` target that binds to nothing exits 1.** The CLI exit code of
  `refs` was 0 for every answer. It is now 1 when the target binds to no
  definition, as for `explain`. The MCP answer of `find_referencing_symbols`
  gives that line as a refusal with `isError` set, "Error calling tool
  'find_referencing_symbols': no symbol matches X". A bound target with no
  reference still exits 0 with `isError` unset. A script that reads the exit
  code sees the change. Such a call does not unlock the search gate. Over the
  251 recorded `refs` calls, 53 exit codes go from 0 to 1, and none goes from
  1 to 0. The `refs`, `explain` and `path` target parameters list the new
  forms. Measured on the tools/list answer with one root: the frame grows by
  92 bytes. `find_referencing_symbols` and `symbols` each grow by 23 bytes
  and 8 cl100k tokens, and `graph` by 46 bytes and 16 tokens. The
  always-loaded set holds the first two, so it grows by 46 bytes and 16
  tokens.

- **The `refs` header splits its count when a row has no binding evidence.**
  The header counts every row, and a `unique` or `name-only-ambiguous` row read
  as a caller beside it. A second line now counts the rows that have binding
  evidence (same-file or resolved-via-import) and the candidates, for example
  "3 rows have binding evidence (same-file or resolved-via-import). 21 are
  candidates (unique or name-only-ambiguous)." or "no row has binding evidence:
  6 are candidates (unique or name-only-ambiguous)." The count covers every
  site before the limit cuts them. The group order and the cut do not change.
  The JSON gains `bound_total` and `candidate_total`. Over the 251 recorded
  `refs` calls, 149 answers gain the line: 115 bytes and 26 cl100k tokens at
  the median, 116 bytes and 26 tokens at p90, 14,968 bytes and 3,410 tokens in
  total.

- **`refs` and `explain` answers carry a binding status and a coverage
  status.** The JSON gains `binding` (`status` bound, ambiguous or not_found,
  the `form` of the target, the count of `definitions`, and for not_found the
  `reason`, the `candidates` and `candidates_omitted`) and `coverage` (`status`
  complete, partial or not_checked, and `skipped_code_files`). Every earlier
  field stays. `target_resolved` reads false for a target that binds to
  nothing, where it read true for a name that no file declares. `explain`
  prints the skipped-file warning that `refs` prints, and its JSON lists the
  skipped files.

- **`expand` and `history` take a `path::name`.** The text before the first
  `::` is a file path, and the prefix comes from the file's language, so
  `crates/json/src/float.rs::float_text` reads as
  `rs:crates/json/src/float.rs::float_text`. A text that parses as a stable id
  keeps that parse. A bare name, a dotted name and a `path:line` stay refused.
  The 523 recorded `refs`, `explain`, `history` and `expand` calls hold no such
  `expand` or `history` call, and all 267 of those answers stay the same.

- **A `find-symbol` miss with usage files exits 0.** The CLI exit code of a
  query that matches no symbol was 1. When a code file spells the name, the
  answer now lists that file, and the command exits 0. The exit code stays 1
  when no symbol matches and no code file spells the name. A script that
  tests for a miss by the exit code sees the change. Over the 676 recorded
  `find` calls above, 69 exit codes go from 1 to 0, 46 stay 1, and none goes
  from 0 to 1.

- **A JSON, TOML or YAML file gives an outline of its keys, not every key.**
  The outline holds the keys to depth 2 (a TOML table header is one level), at
  most 500 per file, all depth-1 keys first. Keys in lists are left out. A
  scalar shows its value as the file writes it, with a newline as `\n`, cut at
  40 characters, and a YAML key with no value shows `null`. An object or a
  list shows its type and item count. A key's card names its kind as `key`. A
  kind filter leaves every data key out, and one line counts the keys that
  match. `find-symbol` ranks every code match before the data keys. A key
  whose name or qualified name equals the query gets a card before any folded
  line. The other matching keys of a file fold into one line when there are
  more than three. The answer shows at most five data entries, and one line
  counts the other files and names that room. When no code symbol is listed
  and no kind filter is set, `find-symbol` reads up to 32 MiB of the text of
  the data files, the files that the size cap skipped included. It names the
  first 5 files that spell the query on a line where no outline row starts,
  each with that line, and a note says when the budget left files unread. The
  overview of a data file prints its outline, counts the keys it leaves out,
  and says that nested keys qualify as parent.child. The id of a key outside
  the outline gets a refusal that names the outline. The warning for a skipped
  file no longer names a data file. `FACTS_VERSION` is 6, so every index
  rebuilds. The patch linter's defined-name and near-miss sets read only the
  outline keys. Measured with the release binaries of the base and of the
  outline change, cold index: this repository 158,189 to 12,474 index rows,
  93.5 to 62.2 MB; ansible 278,899 to 66,759 rows, 222.1 to 174.9 MB, median
  of 3 runs 1.53 to 1.34 s, peak RSS 384 to 327 MB; NodeBB 163,405 to 147,624
  rows; element 132,909 to 33,701 rows; the #56 repro (four JSON fixtures of
  2,000 rows) 96,000 to 0 rows, 26.6 to 7.8 MB. Over the 676 recorded
  bench300 find calls, the answers list 25,282 matches before and 11,679 after
  the outline change, and 11,137 after the exact-key, kind and text-search
  rules. The outline change lost one gold-file match: rubocop's
  `AllowModifiersOnAttrs`, at position 2,089 of the outline of
  `config/default.yml`. The text search names that file again: against the
  release build of ea6ed16, no call loses a gold-file match and that call
  gains `config/default.yml`. The text search makes a miss slower, median of
  10 warm runs of `find-symbol --json`: element 0.058 to 0.108 s, and
  protonmail webclients (33.7 MB of data files) 0.136 to 0.253 s.
- **The development commands are cargo's.** `uv sync` installs only the dev
  group (pre-commit, ruff and codespell), and mypy, import-linter, deptry and
  pytest no longer run. The tests run with
  `cargo insta test --check --workspace --test-runner nextest`, and
  `AGENTS.md` lists every gate. The prompt data moved to
  `crates/prompts/data/`, and the agent guide moved to
  `crates/app/data/agent-guide.md`.
- **The agent guide no longer states what the Rust build made false.** The
  section that `agentless-mcp guide --section the-two-surfaces` prints says
  that 0.11.0 removed `--surface v1` and `--surface both`. The gate paragraph
  no longer says that the v1 tools unlock a compatibility surface. The token
  table keeps its rows and says that they were measured when the repository
  held the Python build, so a new run does not reproduce them. Over the
  committed `.txt` goldens the ratio now reads 0.969 to 1.415, derived from
  the recorded counts in `crates/app/fixtures/read/tokens.json`. The band
  paragraph names `crates/app/src/tokens/tests.rs` and the `orient`
  description only. `tools/list` does not change: the one description edit is
  in the v1 `repo_map` text, which no tool serves.
- **Rust tests pin the published token band again.** Three tests in
  `crates/app/src/tokens/tests.rs` replace the band checks of the deleted
  `tests/unit/test_token_counter.py`. They hold the ratio of the recorded
  cl100k count to the chars/4 estimate to 1.10-1.35 on each map golden. They
  check that the `orient` and `repo_map` descriptions publish that band as
  "10-35% higher". They check that the ratio over the `.txt` goldens runs
  below 1.0 on one golden and above 1.15 on another.
- **`read` accepts one flat `[start, end]` pair for `lines`.** A call can
  send `lines: [18, 45]`, and the server reads it as `[[18, 45]]`. The list
  of pairs stays valid, and every other flat list is still refused. The
  300-instance benchmark motivates the change: the server refused 232 of 705
  forced-arm `read` calls that sent one flat pair. The `lines` description
  now reads "One [start, end] range, or a list of them such as
  [[10, 40], [90, 120]]. 1-based and inclusive." A refused `lines` value gets
  one sentence that names both forms: "lines is [[1]], but must be one
  [start, end] pair of 1-based line numbers, such as [10, 20], or a list of
  pairs, such as [[10, 20], [40, 50]]."
- **The tools/list answer is a third smaller, and `operation` is an enum.**
  The six served tool descriptions and their parameter descriptions are
  shorter. The `operation` parameter of `orient`, `symbols` and `read` lists
  its values as a JSON Schema `enum`, made from the operation table in
  `crates/app/src/surface.rs`. An optional parameter is published as its own
  type, without the `anyOf [<type>, {"type": "null"}]` wrapper and without
  `"default": null`. `focus` and `lines` keep their two forms. The server
  accepts the same inputs: an explicit null still reads as absent, and an
  unknown `operation` value still gets the refusal that lists the valid
  values. Every tool, operation and parameter stays, with the same type,
  bounds, required list and `_meta`, and the agent guide no longer calls
  `operation` a plain string. The tools/list answer of the debug
  `agentless-mcp-server` goes from 15,242 to 10,266 bytes, and the cl100k
  count of its six tool entries from 3,092 to 1,956.
- **Text answers are shorter: a one-line receipt, a shorter card, and whole ids
  in the fan-in.** The receipt is one line that starts with the same
  `// agentless-mcp receipt (repository data below)` marker, so a client that
  matches the marker still finds it. The fields follow on that line. An MCP
  answer names the repository only when the server has more than one root,
  and a CLI answer always names it. The JSON `receipt` object does not change.
  A symbol card no longer prints `(language)` or `in class X` on its second
  line: the id prefix names the language, and the qualified name names the
  owner. A card names the owner only when the symbol's own name holds a dot.
  A `find_referencing_symbols` row prints the whole stable id, and the
  `stable ids:` pattern line of each group goes. `RefGroup.id_prefix` and
  `RefSite.name` leave the public API. A batch that the body budget shortens
  can show one more body line, because the card head is shorter. Measured by
  replaying 200 calls from the bench300 transcripts (a sample stratified by
  tool and operation, one cold run per build, one server per root): 738,575
  bytes before and 701,316 bytes after (-5.0%). `symbols find` is -21.1%,
  `find_referencing_symbols` -22.3%, `read dir` -22.7%, `orient map` -1.7% and
  `read slice` -2.8%. Each of the 200 new answers equals the old answer after
  these three changes, byte for byte.
- **A refused call gets one sentence per bad parameter, not the pydantic
  dump.** Each sentence names the parameter and the value that the call gave,
  and it gives the accepted form, for example "limit is 0, but must be an
  integer from 1 to 500." For `lines`, it gives both forms. A name that the
  tool does not take, a wrong `operation` value, a parameter foreign to the
  operation, a missing parameter, the map's limit and the three `read slice`
  refusals use the same form. A wrong `operation` value that another tool has
  gets "Call the tool symbols with operation find." An unknown tool name gets
  the list of tools, not the unplanned-failure text, and the log stays empty.
  Every refusal keeps `isError: true`, and every accepted call keeps its
  answer. The texts are rows of `crates/prompts/data/messages.json`. Measured
  from the fixtures: the 349 refusals of `crates/mcp/fixtures/validate.json`
  go from 96,735 to 23,001 bytes, and the 36 refused calls of
  `crates/mcp/fixtures/calls.json` from 8,875 to 4,427 bytes.
- **A call that gives no data for any item that it names is an error.** Four
  calls now set `isError` true: a `read slice` of a path that does not read, a
  `read slice` whose every range starts past the end of the file, a `symbols
  overview` whose every path fails, and a `symbols expand` where no id
  resolves. The answer has the refusal form and no receipt. It gives the
  reason of each item, one per line, with the same words as before. For
  example, `read(operation="slice", path="no/such.rs", lines=[1, 5])` gave
  "no/such.rs: unreadable: No such file or directory" under the receipt with
  `isError` false. Now it gives "Error calling tool 'read': no/such.rs:
  unreadable: No such file or directory" with `isError` true. A call that gives
  data for some of its items does not change. The CLI `slice` of ranges that
  all start past the end of the file now exits 1, with one stderr row for each
  range. Before, it exited 0 and wrote the reports to stdout:
  `agentless-mcp slice inventory.py --lines 500:600` wrote "unsatisfiable: line
  range 500-600 is beyond inventory.py (134 lines)" to stdout. Now it writes
  "agentless-mcp: unsatisfiable: line range 500-600 is beyond inventory.py (134
  lines)" to stderr. Claude Code runs a `PostToolUse` hook only after a call
  that succeeds, so these calls no longer unlock the search gate. The README
  sentence that said an Agentless call that errored still unlocks was false
  for every answer with `isError` true. The README now says what the client
  does. The guide says the rule next to the refusal paragraph. The changed
  reference outcomes: calls 42, 43 and 45 of the `rich` run in
  `crates/mcp/fixtures/calls.json`, the run `slice_beyond` in
  `crates/cli/fixtures/read/scenarios.json`, and the 4 rows of
  `crates/app/fixtures/read/views.json` whose ranges all fail. Each row of that
  file now records the view's error beside its text.

- **A Rust `use` binds through the Cargo manifests and the module files.** A
  Rust `use` resolved only when the importing file's directory held a file of
  that name, so a `use` of another workspace crate never bound, and a
  cross-crate call fell to `unique` or `name-only-ambiguous`. Each scanned
  `Cargo.toml` with a `[package] name` now declares a crate. Its name is the
  `[lib] name`, else the package name with `-` read as `_`, and its root is
  the `[lib] path`, else `src/lib.rs`. `src/main.rs`, `src/bin/*`, `tests/*`,
  `benches/*` and `examples/*` are their own crate roots. A crate root or a
  `mod.rs` holds its child modules in its own directory, and any other `m.rs`
  holds them in `m/`. A path starts at `crate`, `self`, `super`, a child
  module or a workspace crate, and walks down the module files. The first
  segment that names no module is the item. Inside an inline `mod` body, the
  first `super` of a `use` names the file's own module, and a `self` or
  `super` path in an expression falls back to the name. Use trees, aliases
  and `pub use` re-exports bind, and a glob binds every name of its module and
  what that module re-exports. A segment can also name a module that a file
  re-exports, or the directory of an inline module. Two more binding passes
  read these, over the Rust files only, and only when the scan holds a Cargo
  manifest. A module path `a::b::name`, with each segment in lower case, binds
  `name` through that module. A path whose first segment names nothing in the
  repository binds nothing: `std::path::PathBuf` is no longer a candidate for
  a repository function `path`, in `refs` and in `explain`. A path whose
  first segment names a `mod` item of the file that no module file holds, such
  as an inline module or a `#[path]` module, falls back to the name.
  `#[path]`, `include!` and macro-made modules are not read, and a path inside
  macro arguments falls back to the name. The TOML extraction stores the
  manifest values as a typed fact. A value that is not a plain one-line string
  is absent, and a manifest without a package name declares no crate. An
  `Import` gains `inline_depth`, the count of inline `mod` bodies around it,
  and the facts of a Rust file list the names of its `mod` items.
  `FACTS_VERSION` is 9, so every index rebuilds once.
  - Measured with a dump of every resolved site, a measurement patch on the
    release build of this change that does not ship, against the same dump of
    the base, on this repository at c2daf41 and four snapshots. Rust sites at
    `resolved-via-import` go from 679 to 25,348 here, 190 to 71,519 in ruff, 0
    to 3,638 in ripgrep, 220 to 55,951 in nushell and 97 to 7,344 in tokio.
    The cross-crate rows among them go from 0 to 7,429, 37,199, 646, 40,753
    and 1,013. Here, the Rust sites at `unique` go from 36,135 to 19,207 and
    at `name-only-ambiguous` from 85,235 to 73,536; these counts include the
    two entries below. 109, 157, 7, 356 and 111 sites bind another definition
    than before: aliases such as `use app::ops::Value as Declared`, and
    qualified calls such as `hook::erosion` in a file that defines its own
    `erosion`. In the GF design, 20 of 20 sampled promoted sites and 8 of 8
    rebound sites read correct in the source. Against the design's
    prototype, the rows differ in three ways. On nushell, in
    crates/nu-command/src/example_test.rs, `use super::super::{Ansi, ...}`
    inside `mod test_examples` reaches the crate root, so 42 more sites go to
    `resolved-via-import` and 24 more sites bind. A path from a `mod` item
    that no module file holds binds by the name rule again: 3 sites here, 49
    in ruff, 4 in ripgrep, 25 in nushell and 103 in tokio, 160 of them
    same-file. A `self` or `super` path inside an inline module goes from
    `resolved-via-import` to same-file: 6, 19, 0, 33 and 19 sites. The
    file-graph edges, the imports and the cycles do not change with the last
    two.
  - The resolved imports show the module cycles inside a crate. `cycles` goes
    from 1 to 20 here, 1 to 33 in ruff, 0 to 6 in ripgrep, 0 to 29 in nushell,
    0 to 21 in tokio and 0 to 1 in teleport. Each is a mutual `use` between
    the modules of one crate, for example crates/app/src/ops.rs re-exports
    ops/table.rs, and table.rs uses `super::{Arity, ...}`. Rust permits them,
    and `cycles` lists them. The patch lint's new-cycle check reads the same
    edges, with the patched manifests, so a patch that closes such a cycle
    gets a finding.

- **A Rust lifetime or label is no reference.** The identifier inside `'a` or
  `'outer` was a reference, so `'a` was a candidate for every definition named
  `a`: `explain rs:crates/graph/src/rank.rs::pagerank` listed `references a
  [lua:tests/characterization/fixtures/complexity_lua/sample.lua::a]`. Rust
  gets its own role rule (`roles = "rust"` in
  crates/syntax/languages/rust.toml). It skips the identifiers under a
  `lifetime` or a `label`, and it stores the module path that qualifies the
  last segment of a path. The role stays `reference`. Measured with the same
  dumps, from the line text of the sites that leave: lifetimes and labels were
  2,423 `unique` rows here, 9,660 rows in ruff, 122 in ripgrep, 186 in nushell
  and 1,754 in tokio. The explain answer above has no Lua row.

- **A name-only candidate stays inside its language family.** The `unique` and
  `name-only-ambiguous` tiers, the file graph's name and base-class edges, and
  the `refs` spellings took every definition of a name in any language, so a
  Rust function was a candidate for a Python fixture method of the same name.
  A family is a set of languages whose code can name each other's symbols:
  JavaScript, TypeScript and TSX; C and C++; Java, Kotlin and Scala. Each
  other language is a family of its own (`Language::family`). The resolver's
  name-only match keeps the definitions in the family of the spelling file,
  the file graph keeps the targets in the family of the source file, and
  `refs` keeps the spellings in the family of the definition. Imports and
  same-file bindings do not change. A name defined in two families can become
  `unique` in each. The guide's tier table now says that `unique` and
  `name-only-ambiguous` count the definitions in the family of the referencing
  file. Its `refs` example on django uses `--limit 500` and other groups,
  because the `jquery.min.js` row it showed leaves. The
  `find_referencing_symbols` description says the same of `unique`: its
  tools/list entry grows from 1,366 to 1,413 bytes and from 248 to 256 cl100k
  tokens, measured with the release binaries of f7b0d89 and of this change,
  one `--root`.
  - Measured with the same dumps. The candidate rows with a candidate in
    another language go from 12,483 to 4 here, 58,445 to 3 in ruff, 259 to 0
    in ripgrep, 1,563 to 0 in nushell, 39,926 to 24,028 in tutanota, 33,135 to
    10,868 in matplotlib and 74,445 to 3,003 in teleport. Every row left is
    inside a family. The file-graph name edges between two languages go from
    3,866 to 1, 83,487 to 1, 25 to 0, 273 to 0, 16,698 to 5,578, 6,411 to
    2,947 and 31,467 to 38. Real edges leave too. In teleport, Go calls a
    Rust `extern "C"` function through cgo (`C.write_rdp_pointer` in
    lib/srv/desktop/rdp/rdpclient/client.go, 4 sites). In tutanota, 75 Swift
    sites had only C candidates, and they now bind nothing: 73 are calls of C
    functions that the bridging headers declare (`TUTSLog` 53, `sqlite3_*`
    20), and 2 are Apple protocol names that an Objective-C header spells.
    Swift stays a family of its own. A measurement build of 0fb8b20 with Swift
    in the C family keeps the 75 sites, but gives 152 C and C++ sites a Swift
    candidate and adds 697 name edges from a header to a Swift file; 15 of 15
    sampled C rows are spelling only, such as the parameter names `from` and
    `init` in the openssl headers.
  - The ranking of the three entries, measured with the release build of
    this change against the build of 5d4f81b. The Loc-Bench retrieval tier
    ranks other files in 45 of 150 instances seeded and in 72 of 150
    no-seed. In the GF design's runs of one rule at a time, the family rule
    alone gives these counts. MAP moves -0.0009 [-0.0027, +0.0007] seeded
    and -0.0015 [-0.0055, +0.0022] no-seed (paired bootstrap, 95%).
    Recall@10 moves +0.004 seeded (4 gold files enter the top 10, 2 leave)
    and -0.011 no-seed (1 enters, 3 leave). Over the 363 `orient(map)` calls
    of the conf2 hooked and forced benchmark arms, replayed through the CLI
    of both builds, the gold files (`read_core_files`) in the ranked rows go
    from 649 to 654 of 2,209: 8 calls gain one, and 3 calls lose one. The
    release build of b64d502 ranks the 150 lists of each mode and the 363 map
    answers as f7b0d89 does.
  - The changed reference outcomes of the three entries:
    `crates/facts/fixtures/extract_rust.json` (10 cases: 7 for the use trees,
    3 for the lifetimes of `unicode.rs`), the blob pin in
    `crates/store/src/tests/blobs.rs` (version 9, the same digest), the
    `find_referencing_symbols` entry of
    `crates/app/fixtures/surface/surface.json`, the corpora `ext_python`,
    `ext_scripts`, `fixtures_tree`, `shapes`, `tier1` and `tier2` in
    `crates/graph/fixtures/corpora/` (every removed file-graph pair and
    resolver candidate crosses a family, no pair is added, and `fixtures_tree`
    reweights 30 pairs), the runs `health_unmeasured`,
    `health_unmeasured_json`, `health_unmeasured_indexed` and
    `health_unmeasured_indexed_json` in
    `crates/cli/fixtures/read_graph/scenarios.json`, the runs `refs_alias` and
    `refs_alias_json` in `crates/cli/fixtures/read_symbols/scenarios.json`,
    the tier2 `price` fan-in in `crates/render/src/tests/goldens_graph.rs`
    (its Lua row leaves), the site total of one `refs` test in
    `crates/app/src/refs/tests.rs` (8 to 6), and the guide text in
    `crates/app/fixtures/guide/guide.json` and the runs `guide_whole` and
    `guide_section` of `crates/cli/fixtures/read/scenarios.json`. No
    tests/characterization golden and no count in
    `crates/app/fixtures/read/tokens.json` changes.

### Fixed

- **`gate-report` reads a record with an empty `transcript_path` as a call
  with no transcript.** The gate logs `""` when the hook payload names no
  transcript, and the report opened that path as `.` and stopped on the
  first such record ("cannot read the transcript .: [Errno 21] Is a
  directory"), as the Python reference did. Now an empty path names no
  transcript: its findings count as unresolved, as with a missing file, and
  the `Transcripts:` line does not count it. Measured on a real log of
  7,675 records: the report stopped before the change and exits 0 after
  it. This departs on purpose from the reference outcome.
- **cargo deny passes again: rmcp 3.12.0 drops chrono.** chrono is
  unmaintained (RUSTSEC-2026-0543), and rmcp 3.9.0 pulled it in, so
  cargo deny refused the graph. rmcp 3.12.0 makes chrono a default
  feature; this build turns rmcp's default features off, so chrono,
  iana-time-zone and their platform crates leave the graph, and jiff (the
  advisory's recommended alternative) arrives through rmcp. cargo deny
  check: advisories, bans, licenses and sources ok.
- **`hook --help` and `hook <name> --help` print the usage.** Both forms
  were refused with exit 2, as a hook command line that names no hook.
  Now `agentless-mcp hook --help`, `hook -h`, and `hook <hook> --help` for
  each hook name (erosion and the retired gate hooks included) print the
  usage that the refusal holds on stdout and exit 0. `hook install`,
  `hook status` and `hook uninstall` keep their own `--help`.
- **The `similar` section of `trace` takes each candidate's tier from the
  whole fan-in.** A candidate's tier was the strongest tier of its shared
  callers among the sites that the listing kept (500), so past the cut a
  candidate whose callers all sat in the cut part left the rows, while the
  head still counted it and named it unlisted past the limit; its
  `bound_total` was then a floor. Now refs gives each shared candidate the
  strongest tier over every site before the cut, the rows list every
  ranked candidate, and `bound_total` is the exact count. A test cuts a
  600-site listing and finds the candidate that two cut callers share. No
  golden changes: no fixture listing reaches the cut.
- **A panic in the server's update of a kept graph reaches the call as a
  build's panic does.** The update ran on the graph thread outside
  `catch_unwind`, so a panic there ended the thread, and the waiting call
  panicked with "the graph thread ended in a build" in place of the panic
  itself. Now the state ends, the call over that scan resumes the update's
  own payload, and the next call over the scan builds in full (a test makes
  every update panic and counts 2 graphs, 0 updates, 1 rebuild).
- **hook install and hook uninstall refuse a settings file that holds a
  number with no JSON text.** NaN, Infinity and a number past the 64-bit
  float range, such as 1e400 (which the parse reads as Infinity), were
  written back as `NaN` or `Infinity`, which JSON.parse rejects, so Claude
  Code could not read the file. Now the command writes nothing and exits 1
  with the new refusal row `hook_install_not_finite`.
- **hook install and hook status refuse a `--server-name` with a character
  other than an ASCII letter, a digit, `_` or `-`** (exit 2, the new row
  `accepts_server_name`). Claude Code reads the ledger-mark matcher
  `mcp__<name>__trace` as a regular expression, so `a|b` matched every tool
  whose name holds `b__trace`.
- **The server's hook note and hook status read a settings file through one
  function, `app::hooks::file_handlers`, with one decode.** The server read
  each carriage return as a line break and hook status did not, so a parse
  error in a file with CRLF line ends named another character position in
  the note than in hook status. The file list (the user file, then
  `.claude/settings.json` and `.claude/settings.local.json` below the root)
  also has one home, `app::hooks::settings_files`.
- **prompt-map runs in the frame of the other context hooks, and its gate
  log line has their record.** The line is now `ts`, `hook`, `event`,
  `reason`, `session_id`, `agent_id`, then `seeds` and `files` once the hook
  has found them, then `ms`. Before, prompt-map wrote its own record:
  `session_id` second, no `agent_id`, and `seeds` and `files` as null before
  the seed step. An `agent_id` that is not a string is now
  `malformed_payload`, as in the other hooks.
- **A hook whose git fails logs `git_failed` with git's error, not
  `outside_git` or `no_repository`.** The repository lookup of read-card,
  ledger-mark, prompt-map and subagent-map read a git timeout or failure as
  a directory outside every repository. The gate log line now has an `error`
  key when a step failed: git's error (the erosion record's text, such as
  `git rev-parse timed out after 2.0 s`), and the removal error of a
  ledger-reset that cannot remove the main context's entries. brief-record
  still records a brief whose git failed, without a root, and logs the error.
- **read-card reads `cd DIR && VIEW FILE` as a read of `DIR/FILE`.** The
  command must be exactly one `cd` to a folder that the shell does not
  expand (no `$`, `~`, glob or brace), a stand-alone `&&`, and one
  read-before-edit view of one file. Every other compound stays
  `not_a_read`. Agents often prefix a read with a `cd`, and such a read got
  no card.
- **hook install quotes its binary path with `store::shell_quote`, as the
  other printed shell words are quoted.** A path with `=` is now written
  unquoted, and a single quote as `'"'"'`, not `'\''`. hook status reads
  either form as the same path, so an entry written before stays current.
- **The first backup of hook install and hook uninstall is skipped only when
  a regular file holds `settings.json.agentless-backup`.** Before, any entry
  at the name, even a dangling symlink, kept the write from making a backup.
  The backup now replaces a symlink at the name (it never writes through
  one), and an entry that it cannot replace, such as a folder, stops the
  write with its error.
- **brief-record removes the session's brief records that are 60 seconds or
  older when it writes a new one.** Such a record pairs with no subagent,
  and the records stayed until the OS temp cleaner ran. The ledger entries
  keep their bound, the cap of 2,000 per context. A removal that fails puts
  its error in the log line, and the brief is still recorded.
- **`hook install`, `hook status` and `hook uninstall` take `-h` and
  `--help`**, which print the command's usage on stdout and exit 0 (the new
  rows `hook_install_help`, `hook_status_help` and `hook_uninstall_help`).
  Before, each refused the flag as an unknown parameter with exit 2.
- **history and churn now pass each path to git as a literal pathspec, so a
  path with a glob character matches only itself.**
- **Three Python import rules remove false import edges, and some true
  edges of Python 2 code and top-level scripts.** Each of the 10 false
  alarms in 60 blind `cycle_dodge` findings (record:
  docs/analysis/2026-11-05_cycle-dodge-measurement.md) came from one of the
  three forms that the rules fix. The import resolver is shared, so the
  Python import edges of map, refs, explain, cycles, path and `cycle_dodge`
  change with it.
  - An `if` block under a name that the file's imports bind to
    TYPE_CHECKING is a TYPE_CHECKING block: `t.TYPE_CHECKING` after `import
    typing as t`, and `Y` after `from typing import TYPE_CHECKING as Y`. Its
    imports run only for a type checker (`Import.runs` is `type_only`), and
    the clone walk skips the block as it skips `if TYPE_CHECKING:`.
    scb-check 0.1.3 skips only the two fixed spellings. The agent guide's
    clone-share and `clone_delta` paragraphs now say so.
  - An absolute import in a Python file whose directory holds `__init__.py`
    no longer resolves to a file beside the importer: `from math import
    sqrt` in sphinx/util/parallel.py no longer names sphinx/util/math.py. A
    Python file in a directory without `__init__.py` still tries the file
    beside it first. The true edges that this removes, of a Python 2
    implicit relative import and of a top-level script in a package
    directory, are a known limit.
  - `from P import N`, where P/N.py or P/N/__init__.py exists, has no edge
    to P/__init__.py when the importing file is inside package P, because
    such a file runs after P/__init__.py has started. An importer outside P
    keeps that edge, and so does a member that is not a module. So does a
    member that P/__init__.py binds to another object when it loads: `from
    .N import N` binds the class, as do a def, a class and an upper-case
    constant named N, while `from . import N` binds the module. An import in
    a function or under TYPE_CHECKING binds nothing here.

  The facts version goes from 12 to 13, so every tag cache indexes again
  once. The recorded graph corpora `ext_python` and `ext_communities` change:
  6 and 42 rows to a package's `__init__.py` go, with their file-graph rows,
  ranks, communities and paths, and the `ext_python` cycle through
  pkg/__init__.py becomes the cycle of pkg/cycle_a.py, pkg/cycle_b.py and
  pkg/cycle_c.py. No golden changes. Measured with the release build of
  d650012 on the 14 U3 snapshot copies (`lint --since <root> --only
  cycle_dodge --json`): 1,638 rows go to 1,591 (1,567 the same, 24 with
  another chain, 47 gone, 0 new). The 10 sampled false alarms are gone, and
  the 50 other sampled rows remain with the same chain. Of the 83 local
  imports with a comment that names a circular import, 56 are found (59
  before). The 56 are the same 56 of the pilot class dodge, and the 3 that
  the pilot classed local-only or type-only are no longer found. Over the 70
  outside test paths, that is 80.0% (Wilson 95% 69.2% to 87.7%). A
  false-alarm rate of this build is not measured: the 50 rows are not a new
  sample.

  Measured with the release build of f5102e4 against that of 6dce8e5 (record:
  docs/analysis/2026-11-05_python-import-resolution-measurement.md). On
  Loc-Bench, `ranked_files` change in 97 of 150 seeded and 110 of 150 no-seed
  instances, each one of the 123 whose checkout holds a changed Python import
  row or binding. recall@10 moves in 1 seeded instance (up) and 2 no-seed
  instances (1 up, 1 down); the paired bootstrap gives +0.0007 [0, +0.0020]
  seeded and -0.0060 [-0.0200, +0.0020] no-seed, and MAP +0.0037 and +0.0040,
  each 95% interval holding 0. The surface diff changes cycles in 106 of 150
  Loc-Bench answers, explain in 21 of 228, map in 116 of 150 and refs in 1 of
  678; on the U3 copies, 28 of 28, 130 of 242, 28 of 28 and 10 of 242. No refs
  site moves up from a name-only tier, and refs `total` does not change. In a
  read sample of 45 changed lines, the new answer is right in 31, the old in
  13 and neither in 1. The old answer was right for a sibling import that
  only Python 2 or a top-level script resolves (12 lines: 11 in the sympy
  snapshot's pygletplot, 1 in a moto ANTLR branch that runs only as a
  top-level module), and for one `from P import N` whose P/__init__.py
  re-binds N to a class (sentence-transformers' `SentenceTransformer`).

  The exception for a re-bound member (a0c7dd2) keeps that edge. It changes
  no fact, recorded value or golden. Measured with its release build against
  the deployed build of b3969db (same record): on the 14 U3 copies, the
  `cycle_dodge` output is byte-equal, so the 10 false alarms stay gone. On
  Loc-Bench, `ranked_files` change in 5 of 150 seeded and 6 of 150 no-seed
  instances, each one of the 10 whose checkout holds a re-bound member row;
  recall@10 does not move, and MAP and nDCG@10 move by at most 0.0003, each
  95% interval holding 0. The surface diff changes cycles in 5 of 150
  Loc-Bench answers, each with one more cycle, and map in 7 of 150; no refs
  or explain answer changes, and no U3 answer changes. In a read sample of
  20 restored rows, the new answer is right in all 20. Derived: the
  exception keeps 92 of the 7,856 Loc-Bench rows that d650012 removed, and 3
  of the 1,317 U3 rows.

- **The not_checked row of `callee_overlap` for a file that does not parse
  names its own check.** It gave the complexity text: "Complexity is
  measured only for a file that parses. Fix the syntax error, then measure
  the file again." It now gives "Functions are compared only in a file that
  parses. Fix the syntax error, then run the check again.", and the text for
  a file that Python's tokenizer rejects changes the same way.

- **`mod tests { use super::*; }` no longer binds every name of its file to
  the file's methods.** The glob named the file itself, and every bare name,
  field and method call of the file bound to each method of that name at the
  resolved-via-import tier. This gave the callee_overlap false edges `drop` ->
  `Drop::drop` (tokio broadcast.rs) and `heap_limit` ->
  `SearcherBuilder.heap_limit` (ripgrep). The guide's statements that a Rust
  call on a receiver never counts for callee_overlap, and that a call through a
  selector resolves to no edge, now hold for Rust. Measured with `lint --only
  callee_overlap` and the release builds of 81d5a7e and of this change on the
  CO1B reading set: the whole-tree copies of this repository (c2daf41),
  ripgrep-2576 and tokio-6752 go from 32, 11 and 10 rows to 24, 2 and 1, and
  #64 and #66 from 1 and 2 to 0 and 2; the Python trees give byte-equal JSON.
  Of the 33 Rust rows that two blind readers labeled, the 16 false_edge rows
  go (15) or lose the false callee (1); 3 duplicate and 3 sibling rows go too,
  because their shared callees bound only through the glob. 3 rows are new on
  this repository, and a blind reader labeled all 3 sibling.

- **The walk's byte bound counts only the files that a scan reads.** The
  walk refused a tree whose files held more than 200,000,000 bytes, and it
  counted every listed file: images, archives and files over the per-file
  cap too. Each walk, of a git listing and of a tree outside git, now counts
  a file only when a scan reads it: its suffix names a language, and it holds
  at most 1,000,000 bytes. The count can only fall, so a tree that passed
  before still passes. 4 of the 300 bench snapshots held 221.6 to 571.3 MB
  and refused every call that walks the root: orient map, symbols find and
  explain, find_referencing_symbols, the 5 graph operations and read dir at
  the root, over MCP and the CLI. They count 20.1 to 46.0 MB now, and the
  largest count of the 300 is 61.8 MB. With the release binaries of f7b0d89
  and of this change, the recorded orient call of each of the 4 refused in
  0.01 to 0.03 s, and now answers in 0.82 to 2.62 s with 3 of 11, 4 of 14, 2
  of 8 and 4 of 5 gold files, over MCP stdio and the CLI map. On
  teleport-96019, the 17 calls of every tool and operation all answer, where
  10 refused. The guide's capabilities section says what each walk bound
  counts and which calls do not walk the root.

- **A diagram past its edge bound draws its heaviest reference edges, not
  none.** The diagram counted declared and reference edges together, and past
  the edge bound it drew no reference edge. So a diagram whose modules had no
  declared import between them drew 0 edges: over a copy of this repository at
  9c8b293, `graph(diagram, focus=["crates/graph/src/rank.rs"], max_nodes=12)`
  drew 12 modules, 0 edges and "%% 91 reference edges not drawn (edge bound
  40)". The diagram now draws every declared import between the drawn
  modules, and the bound never drops one. Then it draws the reference edges in
  descending weight while the bound has room, with equal weights in node id
  order, so one graph always gives one picture. The template
  `diagram_edges_unlisted` is now "%% {count} lighter reference
  {count:edge|edges} not drawn (edge bound {limit})". With the release
  binary of this change, 5d4f81b, which has none of the Rust entries above,
  the same call draws 40 edges and "%% 51 lighter reference edges not drawn
  (edge bound 40)". With the release binary of b64d502, which has them, the
  same call draws 12 modules, 10 of them not drawn before, and 5 import and
  23 reference edges. That is inside the bound, so no edge is left out and the
  comment line is absent. With the release binaries of 18ffbb9 and of
  5d4f81b, over 40 synthetic diagram calls (12 modules, the focus is the
  first file of a recorded map answer, 39 repositories): diagrams with no edge
  7 to 0, solid edges 879 to 879, dashed edges 95 to 459. 18 answers change,
  and none loses a module or an import edge. 80 path calls over the same
  repositories give the same answers. The guide paragraph "Edge kinds are told
  apart" says the new rule.

The bullets from here to the `path::name` bullet are measured with the release
binaries of 811b348 and of this change, over MCP stdio and the CLI.

- **A refusal of a target that binds to nothing names the skipped code
  files.** The MCP refusal of `find_referencing_symbols` dropped the
  skipped-file warning, and a target in a skipped file read "the scan read no
  file X" for a file that exists. The reason is now "the scan did not read X
  (<skip reason>)" in `refs`, `explain` and `path`. The `refs` and `explain`
  refusals add the warning line after the message, with at most 5 paths, as
  the warning names them. Over a repository whose `pkg/big.py` has 1,717,815
  bytes, `find_referencing_symbols` of `py:pkg/big.py::x` gave "no symbol
  matches py:pkg/big.py::x: the scan read no file pkg/big.py" and now gives
  "no symbol matches py:pkg/big.py::x: the scan did not read pkg/big.py
  (skipped: 1717815 bytes exceeds the per-file cap of 1000000 bytes)", then
  the warning line. Over the 523 recorded calls, 14 MCP refusals of `refs`
  gain the warning line, and no other answer changes.
- **A `path` source that binds to nothing says to pass a candidate as the
  source.** `graph(path)` from `crates/json/src/WRONG.rs::float_text` ended
  "Pass one as the target." It now ends "Pass one as the source."
- **`explain` and `graph(path)` give no data as an error.** An `explain` that
  binds to nothing and a `path` endpoint that resolves to no one node (no
  match, several definitions or a data key) set `isError` false, so a guessed
  name unlocked the search gate. Each is now a refusal with `isError` true,
  as for `refs` and as the CLI's exit 1. Two resolved endpoints with no path
  between them stay an answer. `symbols(explain)` of `HashMap` goes from
  `isError` false to true. Over the 523 recorded calls, 1 `explain` answer
  becomes a refusal.
- **A `path::Type::method` target binds.** `refs
  crates/app/src/endpoints.rs::BindingStatus::as_str` gave "does not define
  BindingStatus::as_str" and exit 1, while `refs BindingStatus::as_str` gave
  529 references. The `::` inside the qualified name now reads as `.`, so
  both give 529 references. `expand` and `history` of the same text gave
  ":BindingStatus: unreadable"; `expand` now gives the body at lines 36-39,
  and `history` gives the 5 commits of that span.
- **A `path:line` into a data file names the key at that line.** `explain
  crates/prompts/data/messages.json:95` said "no symbol in
  crates/prompts/data/messages.json spans line 95", though the key
  `target_no_match` spans it. It now says "crates/prompts/data/messages.json
  is a data file, and its keys are not symbols that refs, explain or path
  bind. The key json:crates/prompts/data/messages.json::target_no_match spans
  line 95. Expand that id to read the key." `explain Cargo.toml:5` names
  `toml:Cargo.toml::workspace.package`.
- **A missed target that names a file lists that file's definitions first.**
  `refs crates/json/src/float.rs::float_text#2 --limit 1` listed only
  `rs:crates/cli/src/args/declared.rs::float_text`, and now lists
  `rs:crates/json/src/float.rs::float_text`. A path written from the root,
  `./crates/json/src/float.rs::float_text`, or as an absolute path below the
  root gave "the scan read no file ./crates/json/src/float.rs" and now gives
  the 24 references. An absolute path outside the root, `/etc/foo.py::x`,
  gives "path refused: resolved to /etc/foo.py, which is outside the root R".
- **The HTTP refusal of `--allow-client-roots` no longer says that the flag
  lets client roots name repositories.** No code reads them. The refusal now
  says "The flag has no effect: only --root and --roots-from name the
  repositories this server may serve."
- **The guide and the skill say what the target binding does.** The `path`
  section said that a dotted name matches on its last segment, so
  `Resolver.resolve` also matched `ToolHandlers.resolve`. It now says that a
  dotted name binds only to an exact qualified name or a module-path match,
  and otherwise binds to nothing and lists the candidates. Its three answers
  now give their `isError` value. The skill says to pass `repo_root` when the
  schema lists it, not on every call.

- **A `path::name` target binds to its definition.** `refs
  crates/json/src/float.rs::float_text` said "resolves to no symbol; these are
  the references to the name float_text, wherever it is defined", then "no
  references", while the stable id gave 24 references. The target fell to the
  name lookup, which split at the last dot and looked up `rs::float_text`. A
  text with a file path before its first `::` now reads as the stable id of
  that file, in `refs`, `explain` and `path`. A `path:line` binds to the
  innermost symbol that spans the line, and `Type::method` reads as
  `Type.method`. Over the 251 recorded `refs` calls, all 20 `path::name`
  calls now bind: 18 go from "no references" to 17 to 34 references, and 2
  keep their 4 rows under a header that names
  `py:openlibrary/core/models.py::User.preferences` in place of the notice.

- **A target that binds to nothing says so, and no answer reads as a
  completed zero.** A name that no file declares got "no references to X
  outside its own definition (complete scan: N files, 0 skipped)". That line
  claimed a definition and a complete search. It now gets "no symbol matches
  X", and the count of the code files that spell the name, or the stable ids
  of the definitions of the name when the target's file or qualifier matches
  none of them. A target never falls back to definitions outside its own
  scope: a stable id, a `path::name` or a qualified name that its file does
  not define binds to nothing, in `refs`, `explain` and `path`. Before, `refs`
  listed the rows of every definition of the last name, and `explain` and
  `path` took another file's symbol, for example `explain
  rs:crates/json/src/WRONG.rs::float_text` explained
  `rs:crates/cli/src/args/declared.rs::float_text`. The notice "resolves to no
  symbol" is gone. Over the 251 recorded `refs` calls, 53 answers change to
  this line: 48 were "no references" for a name that no file declares
  (`find-symbol` counts 0 to 59 files that use the name), and 5 were rows of
  every definition of the last name
  (`models.Image` 4 times, `config.IsValidImage` once), which now list 1 or 2
  candidate ids.

- **A `refs` absence over a scan that skipped a code file says that it is
  partial.** The line read "no references to X outside its own definition"
  under the skipped-file warning. It now ends "in the N files read (partial
  scan: M code files skipped)". A skipped data file does not make the check
  partial, because a data file holds no reference.

- **A Rust `tests.rs` or `testing.rs` is a test path.** The rule read test
  directories, the stem `conftest`, the suffix `_test` and the infixes `.test.`
  and `.spec.`, but not the file that `#[cfg(test)] mod tests;` loads. So a map
  of this repository focused on `crates/git/src/worktree.rs` ranked
  `crates/git/src/worktree/tests.rs` second, and health counted its test
  functions as orphans. Now a Rust file, by its language, with the stem `tests`
  or `testing` is a test: a pure source of the ranking, a test companion,
  outside health, the complexity summary, `clone_delta` and `contract_drift`,
  and under "defined in tests" in shared callers. Over the 144 checkouts of
  the 150 Loc-Bench instances, 51 swe-explore-bench repositories and this
  repository, the rule moves 1, 16 and 112 files. The parent module of each
  one declares it under `cfg(test)` or a test-support feature, so the rule
  moves no product code. A Django `tests.py` stays a source file. Measured
  with the release binaries of bc86507 and of this change on 8d0dbba: health
  goes from "8034 symbols; 1246 excluded" and 247 orphan candidates to "6656
  symbols; 2624 excluded" and 83, and the `worktree.rs` map lists
  `worktree/tests.rs` as a companion instead of a ranked file. The file maps
  of the 150 Loc-Bench instances, with their seeds and `--max-files 20`, keep
  the same ranked files. The guide's test-path sentence names the rule.
- **A test-companion row marks each file that the map does not list.** A row
  names the files that the whole test file references among the seeds, the
  ranked files and, for a test two hops out, the files between. The section
  header says "tests exercising the files above", but a seed that
  `--max-files` cut and a file between appear in no file block. On Agentless,
  `map --focus agentless/fl/localize.py --budget 300 --max-files 3` printed
  "-- file references agentless/util/postprocess_data.py", a file the map does
  not list. Now that name reads `agentless/util/postprocess_data.py (not
  listed)`. The JSON `covers`, the row order and the ranked files do not
  change. Measured with the release binary of bc86507 over the 100 focused
  function maps of 72 Loc-Bench repositories that the token ceiling did not
  trim: 32 of 450 rows in 11 maps named an unlisted file, 14 rows two hops out
  and 18 rows with a cut seed. No golden or recorded fixture holds such a row.
  The mark is the new message `map_companion_unlisted`. The guide says what
  the mark means, and that `covers` names the files of the text row.
- **A count of one takes the singular form in every cut line and count of the
  graph, fan-in, find, explain, expand and map answers, and in two config
  warnings.** The shared `omitted_line` took one plural noun for every count,
  and the other counts chose their noun in code. So the answers printed
  "... 1 more communities not listed (limit 2)", "... 1 more unused exports
  not listed (limit 4)", "including every reference in 1 more files", "the
  per-call limit is 1 symbols", "1 community over 1 files", "diagram of 1
  modules", "unresolved: 1 further ids are not listed", "stoplist in
  .agentless-mcp.json: 1 entries are not bare names ... and were dropped" and
  "1 further unknown keys". Now each of these lines is a row of
  `crates/prompts/data/messages.json` with the `{count:one|many}` field: 56
  new rows. `omitted_line` and the health `plural` helper are gone. At a count
  of two or more the text does not change. Measured with the release binaries
  of 87e8c6e and of this change over 103 calls of health, refs, history,
  communities, cycles, diagram, expand, explain, find and map in this
  repository at 8d0dbba, django-11099, lucene-12022 and element-web: 36
  answers change, each in its note or count lines only, with the same ranks,
  rows and order. The map's rows text is one character shorter for each "1
  more symbol" line, so its measured tokens can drop by one: lucene `map
  --budget 200 --max-files 1` "renders to 204 tokens" now reads 203, and the
  JSON `rendered_tokens` of two recorded maps goes from 175 to 174 and from 54
  to 53. The `%% 1 reference edge not drawn` comment is inside the diagram
  document, so a committed diagram with exactly one reference edge over the
  bound drifts once under `diagram --check`.
- **Each note of the cycles, communities and diagram answers starts with
  `// note:`.** The unresolved-import note of cycles, the weak-partition and
  pass-limit notes of communities, and the two caveats of the diagram printed
  `note:` with no marker, some indented, and the diagram caveat said "the 10
  module(s)". Now each note is a messages row at column 0 in its old place,
  and the diagram caveat counts its modules with the choice field. The CLI
  prints each diagram caveat line on stderr as it is, under the receipt lines,
  in place of `agentless-mcp: note: ...`. The diagram JSON `caveat` holds the
  note sentences without a marker, as the receipt JSON holds its `note`: it
  loses its `note: ` prefix. The map notes (unsettled ranking, budget, capped
  walk, the three nothing-ranked notes) move from literals in the renderer to
  messages rows. The budget note now reads "the 3 ranked files are listed" in
  place of "every one of the 3 ranked files is listed", and "the 1 ranked file
  is listed ... under it" for one file.
- **The empty map and the empty communities answer give one reason.**
  Communities printed "nothing in this repository parsed into files" and the
  map "nothing in this repository parsed into symbols". Both fire when no file
  parsed: a file with no symbol still ranks in the map (measured: one file `x =
  1` gives a one-file map and one community). Both now say "no file in this
  repository parsed".
- **The analyze_structure description states the unused-export rule of the
  code.** It said "a public function no counted edge reaches", and the health
  answer counts "a public function outside a function body". The description
  now says "a public function outside a function body that no counted edge
  reaches". No v2 tool serves it: tools/list stays 10,534 bytes, byte for
  byte (measured on the release binaries of 854c90c, 87e8c6e and this change).
- **An overview with docstrings keeps the doc comments of Go, JavaScript,
  TypeScript, Java, C# and Lua.** The skeleton found a doc comment only by the
  marker nodes of the Rust grammar, so in the other languages the
  `docstrings` option changed nothing: the JSDoc of element
  `src/SdkConfig.ts:95-97` dropped. Now each language's own doc form counts:
  `/**` in JavaScript, TypeScript and TSX (JSDoc), `//` lines and `/* */` in
  Go (go.dev/doc/comment), `/**` and `///` lines in Java (the JDK 25 doc
  comment specification), `///` lines and `/**` in C# (the C# specification,
  annex D), and in Lua `---` lines that go on over `--` lines, and `--[[--`
  (LDoc). `/***` and `////` are not doc comments. A doc comment counts only
  when a named node starts on the line below it, past other comments, so a
  comment above a blank line or above a closing `}` stays dropped. It keeps
  its marker and its first line of text, cut at 200 characters, as a Rust doc
  comment does. A line that holds only markup tags, such as C# `<summary>`, a
  Go directive such as `//go:noinline`, and a Lua line of hyphens hold no
  text. `syntax::Parsed::next_sibling` is new. Without docstrings, nothing
  changes. Measured with the release binaries of 8d0dbba and of this change,
  `symbols` overview over 58 files of element, django, three.js, caddy,
  lucene, ansible, telescope.nvim, flipt and this repository: without
  docstrings, 57 answers are byte-identical and one is the SQL fix below.
  With docstrings, 34 answers gain 954 doc lines and lose none, and 23 do
  not change, among them every Rust and Python file. `SdkConfig.ts` gains
  `/** Resets the config to be completely empty. */`. On 5 files per
  language, docstrings adds 65.0% to the Go answers, 7.1% to JavaScript,
  30.8% to TypeScript, 65.8% to Java, 2.7% to C# and 45.0% to Lua. The
  recorded skeletons with docstrings change in 25 cases of
  `crates/facts/fixtures/skeleton_{go,java,csharp,typescript}.json`.
- **An SQL skeleton drops `/* */` comments as it drops `--` comments.**
  tree-sitter-sql gives a block comment the kind `marginalia`, which neither
  the SQL comment kinds nor the skeleton's list of unlisted comment kinds
  held. The 4-line `/* */` header of flipt
  `config/migrations/sqlite3/1_variants_unique_per_flag.up.sql` stayed in
  its overview, and now it goes. A comment that shares a line with code goes,
  and the code stays. The 3 cases of `crates/facts/fixtures/skeleton_sql.json`
  that hold `/* */` change in all four option sets.
- **`refs` lists no declaration line in any language.** Only the Python
  extractor marks a declaration, so `refs` listed the line that declares
  another definition of the name in every other language. One rule in
  `crates/facts/src/declared.rs` now decides it for every language: a line is
  no reference row when it spells the name no more times than the symbols of
  that name that have their name on that line. A line such as `class
  Migration(migrations.Migration):` spells the name twice and stays a row. The
  resolver keeps its rule: it binds no spelling on a symbol's name line.
  Python answers change for one reason: a module-level constant that two or
  more files define is a declaration, and its line is no longer a row.
  Measured with the release binaries of 8d0dbba and of this change on
  lucene-12022: `refs JavaLoggingInfoStream --limit 10` went from 5
  references, with the class line @35 and the constructor lines @47, @59 and
  @70, to 1 reference. On django-15161, `refs DATE_FORMAT --limit 10` went
  from 78 references, 77 of them the constant's own lines in the locale files,
  to 1. Over every bare name that a declaring line spells, the rows that the
  rule drops are 3,187 in this repository (3,022 Rust, 39 Python), 1,051 in
  django-15161 (1,005 Python, 46 JavaScript), 3,143 in element-web (2,091 TSX,
  1,048 TypeScript) and 40,162 in lucene-12022 (40,126 Java). The lines that
  stay rows because they spell the name again are 85, 266, 5 and 282.
- **A bare name's `refs` header names its definition, or counts them.** A
  bare name with one definition now gets the header of its qualified name,
  `N references to <stable id>`, and the JSON adds `definition`. A name of
  several definitions says how many share it. Measured on django-15161:
  `refs deconstructible` went from "32 references to deconstructible" to "32
  references to py:django/utils/deconstruct.py::deconstructible", and `refs
  as_sql` from "166 references to as_sql" to "166 references to as_sql, a name
  that 90 definitions share".
- **A data file's id that names no key gets the reason that `expand` gives.**
  `explain`, `refs` and `path` took the code path for such an id: "no symbol
  matches", a code symbol of the same name, or "no symbol or file matches".
  Now each gives the reason of `expand`, and the `refs` JSON adds
  `unresolved`. `path` with a data key's id says in one sentence that a data
  key has no edges. Measured on this repository at 8d0dbba: `explain
  json:crates/prompts/data/messages.json::refs` went from the card of
  `rs:crates/app/src/refs.rs::refs`, the first of 4 code definitions named
  `refs`, to "crates/prompts/data/messages.json keeps an outline of its keys,
  and refs is not in it: ...", `refs` of that id from 74 references to the
  code name `refs` to the same reason, and `path
  json:crates/prompts/data/envelope.json::receipt_header
  rs:crates/app/src/refs.rs::refs` from "no symbol or file matches ..." to
  "json:crates/prompts/data/envelope.json::receipt_header is a data key, and a
  data key has no edges: Grep finds the spellings of receipt_header." Six texts
  move to rows of `crates/prompts/data/messages.json`: the two `refs` headers,
  the `path` sentence for a data key, "no symbol matches", "no symbol or file
  matches" and the reason below.
- **The reason for an id that names no symbol claims no earlier state.** The
  reason said "`<path>` no longer defines `<name>`" also for a guessed id. Now
  it says "`<path>` does not define `<name>`". Measured on this repository:
  `expand rs:crates/app/src/refs.rs::never_was` went from
  "crates/app/src/refs.rs no longer defines never_was" to
  "crates/app/src/refs.rs does not define never_was".
- **A path row names a file once, and a step with no line prints no line.** A
  file node is its own label, so each file row printed its path twice, and a
  step that reached an imported file printed `@0`. Now a file row prints
  `[path]` once, and `@N` only when N is above 0. Symbol rows and the JSON do
  not change. The guide's path example shows the current row form. Measured
  with the release binaries of 65b7d1a and of this change on django-15161:
  `path django/db/models/expressions.py django/utils/deconstruct.py` went from
  "-> imports (resolved-via-import)    django/utils/deconstruct.py
  [django/utils/deconstruct.py] @0" (354 bytes) to "-> imports
  (resolved-via-import)    [django/utils/deconstruct.py]" (285 bytes).
- **The body map prints each source line once, and its count lines count
  only the symbols with no body.** The body map seated its first ids and did
  not compare their spans, so a nested function printed inside each body that
  held it. It also emptied each file's rows, so "... N more symbols in this
  file not listed" counted the symbols whose bodies followed. Now an id whose
  lines meet a seated body of its file gives its seat to the next id. A file's
  count, in the text and in the JSON `omitted`, leaves out each symbol that has
  a body. Each note line of a map, a body map and an expand answer now starts
  with `// note: `, the marker of a line the tool writes about itself: the
  shortened-bodies note, the unsettled-ranking note, the budget note, the
  companion-walk note and the three nothing-ranked notes. Measured on
  django-15161, `map --focus django/utils/deconstruct.py --granularity body
  --budget 1500`, 2 files: 49 distinct lines with 34 of them printed two or
  three times, to 77 distinct lines with none printed twice, and the count
  line of deconstruct.py from 4 (all 4 had a body) to 2.
- **A diagram label keeps the underscores of a path.** The label sanitizer
  merged every run of underscores, so `django/conf/__init__.py` printed as
  `django/conf/_init_.py`. Now only a run of replaced characters becomes one
  underscore. Mermaid prints the text of a quoted label as it is written
  (mermaid.ai flowchart syntax, "Special characters that break syntax"), so
  the label needs no escape. On django-15161 the default diagram has 17
  `__init__.py` labels, and it grows from 4,372 to 4,406 bytes.
- **Two communities never have the same label.** A label was the directory
  that a strict majority of the members share, so many communities had the
  same label, and `repository root` named no member. Now a community of one
  file has that file as its label. Any other community has `<directory>
  around <hub>`: the majority directory or `repository root`, and the member
  with the most edge weight inside the community, the first in path order on
  a tie. Measured over the whole partition of django-15161, element-web and
  this repository at ea6ed16 (861, 233 and 312 communities), the label values
  that two or more communities shared went from 168, 11 and 47 to 0. The default
  communities answer grows from 13,265 to 14,042 bytes (+5.9%), 13,726 to
  14,507 (+5.7%) and 10,713 to 11,407 (+6.5%). The grouped diagram grows from
  5,554 to 6,361 bytes (+14.5%), 5,499 to 6,290 (+14.4%) and 2,903 to 3,508
  (+20.8%). Its subgraph titles are cut at 60 characters. After the cut, no
  two shown titles are equal (base: 18, 16 and 7 subgraphs shared a title).
- **A function nested in a function or a method is not an unused export.**
  `health` listed a nested closure, such as `action.decorator`, as an unused
  export and as an orphan candidate. Now a function whose parent is a function
  or a method of the same file is not an export. It can still be an orphan
  candidate. The section header reads "public function outside a function
  body, no counted edge in". Measured on django-15161: unused exports 447 to
  285, orphan candidates 321 to 321. On element-web (190 and 94) and this
  repository (309 and 236) the counts do not change: their extractors emit no
  nested function.
- **The overview of a Rust or Lua file keeps the lines under a comment.** The
  default overview and the `--docstrings` overview both had the defect. The
  skeleton planned a node inside a comment as a comment of its own: the
  `doc_comment` of a Rust `///`, `//!` or `/** */` comment, and the content of
  a Lua comment. A `///` line lost its text and took the next source line, so
  a field printed as `///    pub schema: i64,`, and a Lua comment left `--`.
  Now the default overview drops Rust doc comments and Lua comments whole, and
  every declaration line prints whole. With `--docstrings`, a run of `///` or
  `//!` lines prints its marker and its first line of text, and a `/** */` or
  `/*! */` comment prints on one line, at most 200 characters. Lua comments
  stay dropped. The reference skeletons change in 3 Rust cases and 8 Lua
  cases. Measured with the release binaries of the base and of this change:
  36 files in 21 languages with no Rust doc comment and no Lua comment give
  the same output in both modes, byte for byte. In 12 Rust and Lua files,
  each changed line is a comment line or a source line that a comment covered.
- **`refs` resolves a qualified name such as `Class.method`.** The name lookup
  confirmed a dotted name only when a module path came before the qualified
  name, so `refs Value.as_sql` said "resolves to no symbol" and listed every
  `as_sql` in the repository. Now `refs` and `explain` share one resolution: a
  dotted name that no path confirms names the definitions whose qualified name
  it spells. When it names one definition, the header names that definition's
  stable id, and the JSON adds `definition`. Measured on django-15161 with the release binaries of the base and
  of this change: `refs Value.as_sql` went from 260 references under the
  "resolves to no symbol" notice to "166 references to
  py:django/db/models/expressions.py::Value.as_sql", and `refs
  Expression.identity` from 24 to 14, with its own lines 398, 404 and 413 gone.
- **A declaration is no longer a reference.** `refs` listed the line that
  declares a same-name definition, such as `def as_sql`, as a name-only
  reference. Now `refs` drops each site that the extractor marks as a
  declaration. Only the Python extractor marks declarations. On django-15161,
  `refs as_sql` went from 260 to 166 references and `refs deconstruct` from
  353 to 275. The difference is 94 and 78, the number of `def` and `class`
  lines of each name. The CLI fixture rows `refs_bare_name`, `refs_cut` and
  `refs_cut_json` change from 10 to 9 references: the declaration `def helper`
  at a.py:1 is gone.
- **`explain` lists at most `limit` other definitions, then a count line.** It
  listed every other definition of the name as `also defined at`, whatever the
  limit. Now the text ends the list with "... N more definitions not listed
  (limit L)", and the JSON adds `alternatives_omitted`. A qualified name that
  names one definition has no alternatives. The guide's `explain` and `path`
  sections now say so. On django-15161, `explain
  Value.as_sql --limit 3` went from 89 rows and 7,845 bytes to 0 rows and 1,030
  bytes, and `explain deconstruct --limit 3` from 76 rows and 7,801 bytes to 3
  rows, the count line and 1,598 bytes.
- **`explain` and `refs` resolve a data key's stable id.** Data keys stay out
  of the name graph, so `explain` said "no symbol matches" and `refs` said
  "resolves to no symbol" for an id that `expand` and `history` resolve. Now
  both resolve the id with the resolver that `expand` uses. `explain` prints
  the key's card and the sentence "ID is a data key, and a data key has no
  fan-in: Grep finds the spellings of KEY." `refs` prints only that sentence,
  and its JSON adds `data_key`. Before, `explain toml:Cargo.toml::workspace.package`
  on this repository explained the Rust function `package` in
  xtask/src/layers.rs. Now it prints the table's card.
- **The `find_referencing_symbols` description explains two marks again.**
  The shorter surface had dropped two sentences. The description says again
  that the tier 'unique' means only that the repository defines the name one
  time, not that the two files are connected. It says again that a group
  marked 'locals not checked' comes from a language that has no scope
  analysis. Measured from the release `agentless-mcp-server`, one stdio
  session: `tools/list` goes from 10,266 to 10,479 bytes, and the cl100k count
  of the tool entry from 221 to 266.
- **The tools agree on when a call that gives no data is an error.** The same
  missing file gave `isError` true in `symbols locate`, but false in `read
  slice`, `symbols overview` and `symbols expand`. A path outside the root gave
  true in `read slice`, but false in `symbols overview`. A reversed range gave
  true, but a range past the end of the file gave false. Measured with the
  release binaries of the base 4ad5177 and of this change, MCP stdio on this
  repository, `isError` before and after: `read slice` of `no/such.rs` with
  `lines` or `whole_file`, of the directory `crates`, and of
  `Cargo.toml` lines 90000-90005: false to true. `symbols expand` of
  `rs:no/such.rs::nope` or `rs:Cargo.toml::nope`: false to true. `symbols
  overview` of `no/such.rs`, `../out.py` or `README.md`: false to true. The
  partial calls `read slice` of `Cargo.toml` lines 1-2 and 90000-90005, and
  `symbols overview` of `no/such.rs` and `Cargo.toml`, give the same text as
  before. A surface diff of 70 calls of `read`, `find`, `overview` and
  `expand` over element-web, django-15161 and tokio-6752: 46 answers are the
  same, 21 changed by this rule, and 3 by the next fix.
- **The `find` line for unlisted data files counts the files that it does not
  name.** The list ended with three dots and then the template's period, so the
  line showed four dots. Now it ends as the line for data files outside their
  outline ends. On element-web, `symbols(operation="find", name="Failure to
  create room")` went from "src/i18n/strings/el.json (1), .... This answer"
  to "src/i18n/strings/el.json (1), ... 41 more. This answer". No other
  message ends a list with three dots before its period.
- **A definition's span starts at its first decorator, attribute or overload
  signature.** The span left out a Python decorator, a Rust outer attribute
  such as `#[derive]`, a TypeScript decorator in a class body or before
  `export`, and the overload signatures of a TypeScript function or method.
  `find`, `expand`, `locate`, `history`, the map and `health` now give the
  span from that first line. A Java, C#, Kotlin, PHP, Scala, Swift or C++
  grammar puts the annotations inside the definition, so those spans do not
  change. The stable id and the name do not change. A symbol also stores the
  line of its name. The slice scope header, the declarations that the
  reference resolver skips, and the patch checks use that line. A reference on
  a decorator, attribute or overload line now belongs to that definition, and
  an overload signature is no longer a reference to its own function.
  `FACTS_VERSION` is 7, so every index rebuilds. Measured with the release
  binaries of 4ad5177 and of this change: on django-15161, `find F` went from
  `@582-609` to `@581-609`, and `expand` shows line 581
  `@deconstructible(path='django.db.models.F')`. `path` from `F` to
  `deconstructible` went from 3 hops to 1, and `refs deconstructible` names
  the decorated class where it said "(module level)". On element, `expand
  SdkConfig.get` went from `@69-77` to `@67-77`, with its two overload
  signatures, and `refs SdkConfig.get` from 2,019 to 2,017 references. On
  lucene, a slice in an annotated method gives the scope header
  `77|   public void message(String component, String message) {` where it
  gave `76|   @Override`. The index moved 5,118 of 35,064 symbol starts on
  django-15161, 8 of 33,701 on element and 2,593 of 12,620 on this
  repository, and each moved start is the first line of the decorator,
  attribute or overload run above the old start. Of the 266 core
  gold regions of the flat60 bench instances, 2 start on an attribute or
  decorator line that the old span left out, and 4 of the 1,065 optional
  regions do. A forced index took the same time, median of 5 runs: django
  0.49 to 0.49 s, element 0.37 to 0.38 s, this repository 0.42 to 0.43 s.
- **A TOML table ends at its last key.** The span of a table ran over the
  blank lines up to the next header, so `[toml:Cargo.toml::workspace.package]`
  was `@5-13` and line 13 was `[workspace.dependencies]`. Now it is `@5-11`. A
  table with no key ends at its header line. On this repository, 408 table
  ends moved.
- **An elided body keeps the code after it on its last line.** The overview
  of `impl Area for i32 { fn area(&self) -> f64 { 0.0 } }` printed
  `impl Area for i32 { fn area(&self) -> f64 { ... }` and lost the impl's `}`.
  A JavaScript callback lost its `);` and an arrow function its `;`. Now the
  overview keeps the text up to the end of the outermost node that ends on
  that line, and a comment after it still goes. The reference skeletons
  change for 10 C#, Java, JavaScript, Rust, TSX and TypeScript source files:
  28 cases with their variants, 112 strings in all.
- **An SQL overview keeps `COMMENT` clauses and `COMMENT ON` statements.** The
  overview dropped every node whose kind name holds "comment", so `name TEXT
  COMMENT 'the display name'` lost `COMMENT`, and `COMMENT ON TABLE users IS
  '...';` printed as `;`. Now the overview drops the comment kinds of the
  language, and the block comments of Kotlin and Swift and the HTML comments
  of JavaScript.
- **The guide no longer says that a code overview has line numbers.** The
  skeleton section said "It preserves original line numbers, so a line you see
  here is a line you can slice", but a code overview prints none. It now says
  that the CLI option `--numbers` puts `N|` before each line, that the
  `overview` operation has no such option, and that a data-file overview gives
  each key's line as `@N`. Measured with `skeleton` and `skeleton --numbers`
  on 5 files (django expressions.py and deconstruct.py, element SdkConfig.ts
  and languageHandler.tsx, this repository's values.rs): numbers would add 18
  to 3,703 bytes per file, 3.7 to 25.0 percent, and 5,385 of 26,463 bytes in
  all (20.3 percent).
- **The macOS CI and release jobs pass again.** The modularity of a community
  partition squared each community's share with the platform `pow`. Apple's
  `pow(x, 2)` differs from glibc's by one ulp at a near-tie, so the macOS jobs
  rewrote the graph fixtures with the Python reference of tag `v0.11.0rc1`
  before the tests. That reference cannot write the fixtures of this tree,
  which now hold a `name_line` in each symbol row and the new community
  labels, so the step failed on both macOS targets. Now the share is the
  product `ratio * ratio`, which IEEE 754 rounds correctly on every platform.
  The step and `scripts/platform_graph_fixtures.sh` are gone. On Linux,
  `cargo insta test --check --workspace --test-runner nextest` passes 1407 of
  1407 tests with no expected value changed, as on the base.
- **`find-symbol` lists a name in the case of the query first.** The match
  ignores case, and so did the rank: every name equal to the query in any case
  shared one tier, and the path broke the tie. Now the tiers are the name as
  the query writes it, the name in another case, an exact qualified name, a
  name prefix, and every other match. The data keys that get an exact card
  stay the same. Measured on django-15161 with the release binaries of 65b7d1a
  and of this change: `find Value` moved the class `Value` from row 8, after
  seven `value` methods, to row 1. `find Value` with limit 5 did not list the
  class, and now lists it first. `find F` with limit 5 went from the minified
  xregexp `f` first and the class `F` second to `F` and `DateFormat.F` first.
  Over the 676 recorded bench300 find calls (668 answered by both builds), no
  call gains or loses a gold-file match, the 3,779 listed rows and the 11,137
  matches stay the same, and 10 calls list the same rows in another order.
- **A count of one takes the singular form.** 17 message rows printed a plural
  noun after a count of 1, such as "1 data keys match", "in 1 data files",
  "(1 ids)", "1 files were skipped", "1 newest commits shown" and "(1 lines)".
  A message template can now hold a choice field, `{count:one|many}`, which
  prints the first form for a count of 1 and the second form for any other
  count. `cargo xtask generate` refuses a choice on a text value, a choice
  with a malformed body, and a choice whose count the template does not print.
  The 17 rows use it for their nouns, verbs and pronouns: "1 data key
  matches", "1 file was skipped and is absent", "1 entry that names no gated
  check ... It is ignored". A count other than 1 prints as before. Measured with
  the release binaries of 65b7d1a and of this change on django-15161, element
  and this repository: `find eslint` went from "occurs in 1 data files outside
  their outline" to "occurs in 1 data file outside its outline", `expand` of a
  repeated id from "(1 ids)" to "(1 id)", `history` with limit 1 from "1 newest
  commits shown" to "1 newest commit shown", and a slice of the one-line
  `rustfmt.toml` from "(1 lines)" to "(1 line)".
- **`cycles` names its order when a limit cuts the list.** The rows run
  shortest chain first, and no answer said so, so `cycles --limit 2` on element
  left out a 755-file knot with no word on why. The cut line now ends with the
  order, and a cut of one cycle says "cycle": element `cycles --limit 2` went
  from "... 2 more cycles not listed (limit 2)" to "... 2 more cycles not
  listed (limit 2, shortest chain first)", and django `cycles --limit 15` from
  "... 1 more cycles not listed (limit 15)" to "... 1 more cycle not listed
  (limit 15, shortest chain first)". An answer that no limit cuts does not
  change.
- **The guide's example answers are answers of this build.** The `explain`
  example still showed the old card ("reports.py:29-44  function (python)",
  rows "references SEPARATOR    reports.py:9    [id]", a fan-out of 8). It is
  now the answer for `reorder_report` on the `repo_py` fixture, and a test
  holds it equal to the explain golden. The test companion row said "covers",
  and the answer says "-- file references". The tier headers said "(1
  references, same-file)". The shared-callers rows showed `id    file:line`,
  and the answer shows `[id] @line`. The expand cut marker, the resolve-locs
  reason, the index line (`tags.db`, now `agentless.db`) and the
  `verdicts.jsonl` candidate record were also out of date. Each one is now a
  real answer, cut to the lines its paragraph needs, and a second test holds
  the companion example equal to the map golden of `repo_py_tests`.
- **The guide says how a test file can still rank in the map, and which files
  are tests.** It said that a test never enters the ranked map. The rule only
  stops rank from flowing back along a test's own references: a test still
  ranks in a map with no focus, and when a ranked file references a name that
  the test defines. On django, the unfocused map ranks `django/test/__init__.py`.
  On this repository, a map focused on `crates/render/src/receipt.rs` ranks
  `crates/render/src/tests/rows.rs`. The map section now states the test-path
  rule once, with what it reads as a test (`django/test/`) and what it does
  not (a Django `tests.py`). The shared-callers section refers to it.
- **The guide states the order of `refs` groups and of `find-symbol` cards.**
  `refs` groups come in path order and in tier order within a file, so on
  django `refs F` lists the name-only `jquery.min.js` group second. The limit
  takes one site per file in turn. The `find-symbol` section names the five
  tiers above.
- **A cross-crate Rust call reaches a binding tier.** The owner's review of
  2026-10-25 (defect 2) found every cross-crate call of `float_text` at
  `name-only-ambiguous`. On this repository at c2daf41, `refs
  rs:crates/json/src/float.rs::float_text` now gives binding evidence for 10
  of its 24 rows, where it gave 3. The rows that stay candidates are paths
  inside macro arguments (`format!`, `json!`) and the spellings of the cli
  crate's own `float_text`. At 9c8b293, `refs
  rs:crates/graph/src/rank.rs::pagerank` gives 13 of 13 rows at
  `resolved-via-import`, where it gave 1, and `path crates/app/src/map.rs
  crates/graph/src/rank.rs` finds 2 hops over imports, where it found no path.
- **No candidate edge crosses a language family.** The review (defect 5) found
  `explain rs:crates/app/src/budget.rs::allocate` listing a fan-out reference
  to `Inventory.remove` in a Python fixture. On this repository at c2daf41,
  its fan-out goes from 27 to 24 rows: the 3 `Inventory.remove` rows of the
  Python and TypeScript fixtures leave. Its 6 fan-in rows go from `unique` to
  `resolved-via-import`.

## 0.11.0rc1 -- 2026-10-23

The implementation moves from Python to Rust. 0.11.0rc1 is a pre-release on
PyPI: `uv tool install agentless-mcp` and `uvx agentless-mcp` skip it and stay
on 0.9.1, and `agentless-mcp==0.11.0rc1` selects it. The 0.10.0 tag never
reached PyPI, so the changes of the 0.10.0 section below reach PyPI with this
release. The Rust build answers as the Python tree at 8930bd6 does, apart
from the deviations under Changed and Removed. On the release candidate
93fa5ed, `tools/list` is byte-identical to the Python build's (15,120 bytes,
live over stdio and HTTP), 0 of 1,206 read-surface answers changed (`cycles`,
`explain`, `map` and `refs`), 0 of 150 Loc-Bench rankings changed, and 10 of
66 stdio probe answers differ, each of them a deviation that this entry
lists. The black-box harness, 42 subprocess tests, passes on both builds with
an empty diff.

### Added

- **The hooks are in the binary.** `agentless-mcp hook gate-check` and
  `agentless-mcp hook gate-mark` do the work of
  `contrib/hooks/agentless_gate_check.py` and `agentless_gate_mark.py`, and
  `agentless-mcp hook erosion` does the work of
  `contrib/hooks/agentless_erosion_gate.py`, with no Python. The gate
  commands use the same marker path and format as the scripts, so a session
  can move between the two forms. The scripts still work with this release,
  because they import the standard library only.
- **`agentless-mcp gate-report` replaces
  `contrib/hooks/erosion_gate_report.py`.** It reads the same log and writes
  and scores the same CSV, so a trial that started under Python continues. A
  log that the Python hook wrote gives byte-identical output from both
  reports. Its usage and error lines name `agentless-mcp gate-report`.
- **`lint --fail-on SEVERITY[,SEVERITY...]` makes a finding fail the
  command.** The severities are `warning`, `advisory`, and `not_checked`. A
  finding with a listed severity exits 3, after the report is printed. Exit 1
  still means the run failed, so CI can tell a broken run from a failed gate.
  Without the flag, `lint` exits 0 on a run that happened, as before. An
  unknown severity is a usage error (exit 2).
- **The communities report says when its partition is partial.** The JSON
  form adds `"converged"`, and the text form adds one note when community
  detection stopped at its pass limit before the partition settled. The
  service always had the flag and dropped it on the way to the report.

### Changed

- **The implementation is Rust.** The wheel holds two native commands,
  `agentless-mcp` and `agentless-mcp-server`, and no Python package, so
  `python -m agentless_mcp` and `import agentless_mcp` fail. The wheels cover
  Linux x86_64 and aarch64 with glibc 2.34 or later, and macOS arm64 and
  x86_64. On another platform the install builds the sdist, which needs a
  Rust toolchain and a C compiler. The `mcp` and `tokens` extras are empty,
  and they stay so that `agentless-mcp[mcp,tokens]` installs with no warning.
  The binary holds the server and the tiktoken counter.
- **The grammars are linked into the binary.** Nothing is downloaded.
  `--no-auto-warm`, `AGENTLESS_MCP_NO_AUTO_WARM`, `AGENTLESS_MCP_NO_DOWNLOAD`
  and `warmup --no-download` have no effect, and `warmup` lists the linked
  grammars. `capabilities` reports the grammar cache as `(linked into the
  binary)` and the version as `0.11.0-rc.1`.
- **The tag cache is a new file.** Each repository's directory under
  `$XDG_CACHE_HOME/agentless-mcp/` now holds `agentless.db` and
  `agentless.lock`. The Rust build does not read a `tags.db` that an earlier
  release wrote, and the 5 GiB sweep does not count or delete it. Delete
  those files by hand. The MCP server indexes each repository again on its
  first call, and the CLI reads no cache until `agentless-mcp index` runs.
  The reads do not use an `agentless.db` that another build wrote. They note
  `cache kept: rows of another agentless-mcp build, rerun agentless-mcp
  index`, and the next `index` rewrites the rows.
- **A Rust hook beside a Python server has no tag cache.** The erosion hook
  reads `agentless.db`, which only a 0.11.0 server or a 0.11.0
  `agentless-mcp index` writes. Until one of them fills it, `clone_delta`
  gives its `no_tag_cache` row. This is derived from the code, not measured.
- **Latency.** Each figure is the median and p95 (nearest rank) of 60 runs,
  two sessions of 30 after warm-up, with the builds taking turns, on a clone
  of mcp-local at `f17af96` (467 indexed files, 183 Python files under
  `src/`). The Python build is 8930bd6 under Python 3.13.11, and the Rust
  build is b158b3f. The hook figures time one whole hook process for a Write
  of `src/readers/document_readers.py` with a 4-line function appended, with
  `scripts/hook_latency.py`, and each build reads the cache that its own
  `index` wrote. The `map` and `refs` figures time steady-state tool calls on
  one stdio server per build, from the request write to the answer, after
  that build's own `index`: `orient` `map` with the focus
  `src/readers/document_readers.py`, and `find_referencing_symbols` on
  `DocumentContent`. The two builds gave byte-identical answers to both
  calls.

  | Measurement | Python 8930bd6, median / p95 | Rust b158b3f, median / p95 |
  |---|---|---|
  | Erosion hook, no tag cache | 300.4 / 311.7 ms | 14.5 / 15.6 ms |
  | Erosion hook, fresh tag cache | 382.4 / 390.3 ms | 25.4 / 27.0 ms |
  | Erosion hook, cache stale for 19 of 183 files | 464.0 / 472.6 ms | 53.1 / 56.0 ms |
  | Hook process with the gate off | 32.6 / 35.4 ms | 1.8 / 2.1 ms |
  | `orient` `map` over stdio | 715.6 / 835.9 ms | 55.0 / 59.1 ms |
  | `find_referencing_symbols` over stdio | 669.5 / 790.3 ms | 47.0 / 51.4 ms |

- **Root selection reads no client roots.** The server never sends
  `roots/list`. Under stdio, a call with no `repo_root` on a server with
  several roots gets the one root that holds the server's launch directory.
  When no root holds it, or two nested roots both hold it, the call gets the
  refusal that lists the roots. Over HTTP the launch directory is the
  service's own, so such a call always gets that refusal. `capabilities`
  always reports `client roots: none advertised`.
- **The HTTP transport runs on rmcp.** These answers change:
  - A request whose `Host` is not a loopback name, or whose `Origin` header
    is present and is not a loopback origin, gets `403 Forbidden` with
    `Forbidden: Host header is not allowed` or `Forbidden: Origin header is
    not allowed`. The loopback names are `localhost`, `127.0.0.1`, `[::1]`
    and the bound address of `--host`, with any port. The Python build
    served these requests. The check guards against DNS rebinding.
  - The keep-alive comment on an event stream is `:`, sent 15 s after the
    last event. The Python build sent `: ping - <time>` every 15 s.
  - On SIGTERM or SIGINT, a call that ends inside the drain bound
    (`--call-limit` plus `--recache-grace`) gets its answer. The Python build
    cancelled the call at once and sent no answer. A stop with an open
    stream waits up to 1 s more.
  - A connection whose request head is not complete after 30 s is closed.
    The Python build kept it open. An idle keep-alive connection is closed
    30 s after its last response, where the Python build closed it after
    5 s.
  - `/mcp/` is served directly, where the Python build answered `307`. A
    malformed `Host` gets `400`, a `GET` with no session gets `400 Bad
    Request: Session ID is required`, and a body over 4 MiB gets `413`.
  - The server writes no banner and no update check. Over HTTP it writes one
    line at start, `agentless-mcp-server: serving MCP at
    http://127.0.0.1:<port>/mcp`.
  - The restart on upgrade watches the device, inode, and modification time
    of the installed binary. SIGINT ends the server with no traceback.
- **Some protocol answers come from rmcp.** `initialize` no longer
  advertises `logging`, and `logging/setLevel` answers `-32601`.
  `server/discover`, `subscriptions/listen` and the `tasks/*` methods get
  rmcp's error texts. A first message that is not `initialize` or `ping`
  gets rmcp's `-32602` text, and the server then answers `initialize` as
  before. A `ping` before `initialize` gets `{}` in both builds. A cancelled
  request gets no answer.
- **A failed write to stdout while the input is open ends a stdio
  session.** The server writes one line, `agentless-mcp-server: cannot write
  to standard output: BrokenPipeError: [Errno 32] Broken pipe`, and exits
  120. The Python build wrote a traceback and exited 120 or 1. In both
  builds the exit comes when the next input line or the end of the input
  arrives. A write that fails after the input ended, as when a client closes
  both pipes, ends the session normally with exit 0.
- **The search gate trusts only a private marker directory.** The built-in
  gate commands use `/tmp/agentless_gate` only when it is a directory, not a
  symlink, that the user owns and that no group or other user can write.
  Otherwise they count no marker, and the check allows every call. They
  create the directory with mode `0700`, write each marker as a mode `0600`
  file through a rename, and create the write probe exclusively. Under
  `umask 0002` the Python scripts create the directory with mode `0775`, so
  the built-in check then allows broad search until that directory is
  removed. The gate log and the erosion log are created with mode `0600`.
- **`agentless-mcp hook erosion` runs lint in its own process.** It ignores
  `AGENTLESS_EROSION_BIN`. In its log records, `binary` is the running
  executable, and `config_warnings` holds lint's warning texts.
- **`lint` reads `pyproject.toml` as TOML 1.1.** Some documents parse in one
  build only. The Rust build reads the TOML 1.1 forms, a leading byte-order
  mark, a leap second, and the year 0000. It does not parse 81 or more
  nesting levels, an integer outside 64 bits, or `1e400`. The
  undeclared-import check maps no import name through installed
  distributions. The Python build read that map from its own environment,
  and the binary has no such environment.
- **A failure prints one line.** An uncaught failure prints `agentless-mcp:
  internal error: ...` and exits 1, with no traceback. Malformed input gets
  a different error text in several places. A path argument that is not
  UTF-8 and a number with non-ASCII digits are refused, and `~user` stays
  unexpanded. JSON nested past the depth limit, an integer of more than
  4,300 digits, a lone surrogate, an unreadable start-up directory, and a
  port in use each get one line. The commit messages on the port branch name
  each deviation with its text, and
  `docs/analysis/2026-10-10_rust-port-design-records.md` lists the deviations
  of the per-write path.
- **A Rust `impl` names its owner by the type's first name, in symbols and in
  complexity units alike.** A method in `impl<T> Foo<T>` was `Foo<T>.bar` in
  the symbol map and `Foo.bar` as a complexity unit. Both now say `Foo.bar`,
  so the stable ids of methods in generic impls change. An `impl` on a
  primitive type (`impl Trait for i32`) gives its complexity units the owner
  `i32`, where they had none.
- **The erosion checks share one path-scope rule.** Fixture paths are outside
  every check, and `complexity_delta` now skips them too. Test paths are
  outside `health`, `clone_delta`, and `contract_drift`, and `contract_drift`
  now skips them too. `complexity_delta` keeps checking test paths, because
  test code is maintained code. A `testdata` directory, the Go convention, now
  counts as a fixture directory. On this repository, `lint --since d7f0c52`
  no longer warns on `tests/characterization/fixtures/complexity_py/branches.py`
  and `tokenize_rejects.py`. No golden changed.

### Removed

- **The v1 surface, with `--surface v1` and `--surface both`.** The server
  refuses either value at start-up with exit 2, in a message that names the
  fix: drop `--surface`, or pass `--surface v2`. The mapping from each v1 tool
  to its v2 call is in `agentless-mcp guide --section the-two-surfaces`. No
  release on PyPI warned first: the deprecation warning came after the 0.10.0
  tag, and 0.10.0 never reached PyPI.
- **Client roots.** `--allow-client-roots` is accepted and has no effect. A
  server with no `--root` and no `--roots-from` serves nothing: each call
  gets `no repositories are served: ...`, where the Python build served the
  client's root. Pass the repositories with `--root` or `--roots-from`.

### Fixed

- **The HTML export's search handler is valid JavaScript.** It joined its
  matches with a raw line break inside a JavaScript string, which is a syntax
  error. The export now writes the `\n` escape there.
- **A docstring with a string prefix loses its quotes.** `r"""Doc."""` read
  as `"""Doc.""` in skeletons and cards. The prefix is now dropped before the
  quotes are, for `r`, `u`, `b`, `f`, and the two-letter forms.
- **A Python class kind compares whole base names.** `Bar(ProtocolError)` was
  a protocol and `Foo(Enumerable)` an enum, because the test was a substring
  match. The kinds now come from `Protocol`, `Enum`, `IntEnum`, and `StrEnum`
  as whole base names.
- **A Java record is a scope.** A record and its compact constructor were
  missing from the symbol map, and a record's methods named the enclosing
  class as their owner. They now name the record, as a nested class's methods
  name that class.
- **A file that cannot be stat'ed drops out of both walks, with a warning.**
  The bounded walk returned it with size 0, and the git-listed walk dropped it
  without a word. Both now skip it and name it in the log.

- **The erosion gate hook reads `.agentless-mcp.json` with lint's rules.** The
  hook opened the file with no checks, so a config symlinked from outside the
  repository set the hook's modes but not lint's, and a FIFO at that path
  stalled the hook. The hook now refuses anything but a regular file that
  resolves inside the repository, with lint's warning text, and its open does
  not block. A test builds a regular file, a symlink inside and one outside the
  repository, a dangling symlink, a FIFO, and a directory, and asserts that the
  hook and lint make the same decision with the same warning.

## 0.10.0 -- 2026-10-10

### Added

- **`lint` reports `complexity_delta`.** The check compares each edited
  file's whole text before and after the change. It warns when a function
  above the complexity threshold grows, when a function crosses the threshold,
  and when a new function arrives above it. Functions are paired by body, then
  by name, then by rank among functions that share a name, so a rename, a
  move, or a reordering of same-name functions is not a finding. The body pass
  runs across all the files of one candidate, so a function moved to another
  file is paired with its old copy. The hook form sees one file, so there a
  function moved from another file counts as new. Complexity is counted the
  scb-check way. A file that does not parse or tokenize gives one
  `not_checked` row, and the other files are still checked. The lint golden
  gains a candidate that takes `check_report_inputs` from complexity 4 to 11,
  and the two existing candidates' reports are byte-identical.
- **`lint --only CHECK[,CHECK...]` runs a subset of the checks.** When it
  names only pair checks, `lint` skips the repository scan that the patch
  checks need, and `complexity_delta` and `contract_drift` read only the edited
  files. One SEARCH/REPLACE candidate on mcp-local takes 0.15 s with
  `--only complexity_delta` and 1.48 s with every check (median of 5 runs,
  `/usr/bin/time`, `uv run`, tag cache at a generation mismatch).
- **`lint --path REL --after FILE` is the per-edit hook form.** It compares
  the working-tree text at `REL` with the whole proposed text in `FILE` and
  runs the pair checks only. Both sides are read as UTF-8 bytes with their line
  endings kept, up to 1,000,000 bytes each. A side that is larger, unreadable,
  or not UTF-8 gives a `not_checked` row. On one mcp-local file the hook form
  takes 0.16 s through `uv run` and 0.14 s through the installed console
  script (median of 5 runs, `/usr/bin/time`).
- **The lint JSON carries `detail` on a `complexity_delta` finding.** It holds
  `unit`, `match`, `cc_old`, `cc_new`, `sloc_old`, `sloc_new`, and
  `threshold`. No other finding has the field, and the text output does not
  change.
- **Two `.agentless-mcp.json` keys.** `complexity_threshold` (1 to 100,
  default 10) sets the threshold `complexity_delta` uses. `erosion_gate` maps
  `complexity_delta`, `contract_drift`, or `clone_delta` to `off`, `advisory`,
  or `block` for the per-edit hook. A bad value is dropped with a warning, and
  `capabilities` shows both keys in the effective config.
- **`lint` reports `contract_drift`.** The check warns when a change adds a
  silent default or a swallowed error to a boundary module, a file that
  `boundary_globs` matches. It runs 30 syntactic rules across 10 languages.
  They are 22 tree-sitter query entries in `prompts/contract_rules.json`,
  because javascript, typescript, and tsx share four. Examples are
  `get-default-empty` (`data.get("items", [])`) and `except-pass`. Each hit is
  keyed by its rule, the function that holds it, and its text with comments cut
  out. Old and new keys are compared as multisets, so a hit the file already
  had is not a finding, a renamed function keeps its hits, and a hit moved into
  another function is a finding. The multisets span all the boundary files of
  one candidate, so a hit that moves with its function to another file is not
  new, and a function moved into a boundary module from outside brings its
  hits in as new. With no `boundary_globs`, the check gives one
  `not_checked` row per candidate that edits a tier-1 file. A boundary file in c
  or bash gives one `not_checked` row, because those languages have no rules.
  In JSON a finding carries `detail` (`rule`, `unit`, `capture`), and these two
  rows carry `detail.reason` (`no_boundary_globs`, `no_rules_for_language`).
  The hook form with `--only complexity_delta,contract_drift` takes 0.18 s
  through `uv run` and 0.16 s through the installed console script on one
  mcp-local file with `boundary_globs` set. `--only complexity_delta` takes
  0.16 s on the same copy (median of 5 runs, `/usr/bin/time`). The lint golden
  gains a candidate with two hits, and the three existing candidates' reports
  are byte-identical.
- **`lint --since REV` is the review mode.** It compares each file changed
  since the commit `REV` with its text in the working tree, through the pair
  checks only. The changed files come from `git diff --raw -z -M --relative`
  and `git ls-files --others --exclude-standard`, and each old text from one
  bounded `git cat-file blob`. A renamed file is compared at its new path, a
  deleted file has no new text, and an added or untracked file has no old
  text. A binary file, a submodule, an unmerged path, a failed or timed-out
  git call, and a run with no changed file each give a `not_checked` row. A
  symbolic link is not compared. A patch check, `--after`, or a `REV` that
  names no commit is a usage error (exit 2), through the new
  `RevisionUnresolved` error. On a scratch clone of mcp-local, `--since
  HEAD~5 --only complexity_delta,contract_drift --json` (27 changed files, 18
  in tier-1 languages) takes 0.26 s through the installed console script and
  0.28 s through `uv run` (median of 5 runs, `/usr/bin/time`), and 0.30 s
  with `boundary_globs` set. `--since HEAD~50` (156 files) takes 0.85 s
  (median of 3 runs).
- **The lint JSON carries `observed` on each candidate.** It describes the
  new text: `units_over_threshold` (`path`, `unit`, `line`, `cc`, `sloc`),
  `units_changed` (`path`, `unit`, `line`, `match`, `cc_old`, `cc_new`,
  `sloc_old`, `sloc_new`), and `contract_keys` (`path`, `rule`, `unit`,
  `capture`). Each `unit` is the qualified name in the new text. A list is
  present only when its check measured a file, and the text output does not
  change. The lint JSON golden gains `observed` on its four candidates, and
  every finding in it is unchanged. The text golden is byte-identical.
- **`capabilities` lists the lint checks.** Text and JSON (`lint_checks`) name
  each check and the input it reads, `patch`, `pairs`, or `pairs+clones`, from
  the check registry.
- **`boundary_globs` in `.agentless-mcp.json`.** It lists at most 64
  repo-relative globs of at most 256 characters each. `*` matches within one
  path segment, `**/` matches zero or more whole segments, and every other
  character is literal. A list over the cap is ignored whole, and a bad entry
  is dropped with a warning. `capabilities` shows the globs in force.
- **A per-edit erosion gate hook for Claude Code.**
  `contrib/hooks/agentless_erosion_gate.py` runs on each `Write` and `Edit`
  call. It computes the whole text the call would leave on disk, with Claude
  Code's line-ending rule for an Edit, and runs `lint --path --after` with
  `complexity_delta` and `contract_drift`. Each check is `off`, `advisory`, or
  `block`, from the repository's `erosion_gate` key, then
  `AGENTLESS_EROSION_GATE`, then `advisory`. `AGENTLESS_EROSION_GATE=off`
  turns the gate off everywhere. Advisory findings reach the model as
  additional context, and the hook never approves a call. Blocking findings
  stop the call with exit 2. The hook imports the standard library only, stops
  its own work after 10 s, and fails open: a lint error, a timeout, a SIGTERM,
  or an internal error exits 0 and is logged as `degraded`.
  `AGENTLESS_EROSION_BIN` names the binary, and `AGENTLESS_EROSION_LOG` names
  a JSONL log with one record per call. `settings-example.json` registers the
  hook with a 15 s timeout. On one mcp-local file a call takes 0.20 s without
  `boundary_globs` and 0.23 s with them (median of 5 runs, `/usr/bin/time`, on
  a scratch clone).
- **`contrib/hooks/erosion_gate_report.py` turns the gate log into the trial
  figures.** It reads each record's transcript after the session and puts each
  finding in one class: not applied, unresolved, unobserved, acted on, or not
  acted on. It prints the effective false-positive rate per check. It writes a
  seeded sample of up to 30 applied findings per check to a CSV file for
  labeling, scores the filled file, and prints which checks meet the
  advisory-to-block criterion (50 applied findings and a labeled precision of
  90% or more).
- **`health` reports complexity and hotspots.** The CLI subcommand and the
  `orient` and `analyze_structure` operation `health` add a complexity summary
  and a `hotspots` section after the graph sections. The summary gives the
  units measured, the units above `complexity_threshold` (default 10), and
  erosion, over tier-1 source files outside test and fixture paths. Hotspots
  lists the units with the most mass (cc times the square root of sloc), each
  with its stable id or marked metric-only. A file that cannot be measured is
  counted and named with the reason. The walk has its own time budget, 10 s or
  half of an MCP call's remaining allowance, whichever is less, and it tests
  the budget before each checkpoint, so the walk never stops the call for time
  and the graph sections return. A client that cancels still stops the call,
  and so does an allowance spent during the scan or the resolve, before the
  walk starts. On a snapshot of mcp-local `src/` (183 files, 1770
  units), `health` erosion is 0.3500945549598066, equal to scb-check 0.1.3. On
  mcp-local, `health` takes 1.40 s against 0.80 s before (CLI, median of 3).
  Over 144 Loc-Bench checkouts, the orphan, unused-export, and hub sections are
  byte-identical to the previous build, and the walk takes 0.26 s median and
  4.9 s at most.
- **`health` reports clone share.** The complexity summary ends with the share
  of measured source lines that sit inside a Type-2 clone instance: a
  function, loop, branch, or try block of 3 or more lines that has a copy once
  names, literals, comments, and docstrings are ignored. Each line counts once,
  however many copies hold it. The JSON summary carries `sloc`, `clone_lines`,
  and `clone_share`. A file that cannot be indexed is counted and named on the
  `not measured` line, and it leaves both erosion and clone share. On a snapshot
  of mcp-local `src/` (183 files), the 2,513 clone lines of 30,603 source lines
  equal scb-check 0.1.3's `clone_loc` and `total_loc`. On mcp-local, `health`
  takes 2.16 s against 1.39 s before (CLI, median of 3), and the graph sections
  are byte-identical.
- **`lint` reports `clone_delta`.** The advisory names each block a change
  adds that has a copy elsewhere in the repository once names, literals,
  comments, and docstrings are ignored (a Type-2 clone). A block is a function,
  loop, branch, or try statement with 3 or more source lines, in all 12 tier-1
  languages. A finding also needs 40 Type-2 tokens (identifiers, literals,
  keywords, operators, and punctuation), so the guard clauses a lint rule
  writes in one shape are not reported: over mcp-local `src/` and five
  Loc-Bench checkouts, the floor keeps 4 of 183 guard-clause groups and 1,159
  of 2,424 groups. On real diffs it takes mcp-local `--since HEAD~50` from 21
  findings to 2, and the clone_delta self-check on its own change from 8 to
  0. Old and new blocks pair within each file first, then across
  files, so a block moved to another file or renamed in place is not a finding,
  and a new block with no copy is not one either. One finding covers a pasted
  function and the copied blocks inside it, and a function that
  `near_duplicates` reported at the same path and line is skipped. The index
  covers tier-1 files outside test and fixture paths, and a file it could not
  read or parse is counted and named in one `not_checked` row. Python follows
  scb-check 0.1.3: on a snapshot of mcp-local `src/` (183 files), the clone
  groups (200 groups, 545 instances) and the 2,513 clone source lines equal
  scb-check's. The check runs by default over `--candidates` and `--diff`.
  `--path` and `--since` run it only when `--only` names it, because it
  reads every source file. It builds its index only when a change edits a
  file in its scope, once for all the candidates of a run, and it stops the
  index after 10 s and names each file it did not reach in its `not_checked`
  row. In the per-edit form (`--path`) it reads the index from the tag cache
  only, and parses just the edited file and the files that changed since the
  index. Without a tag cache it gives one `not_checked` row with
  `detail.reason` `no_tag_cache` and parses nothing. On a scratch clone of
  mcp-local (228 files in
  scope), `--since HEAD~5 --only clone_delta` takes 0.84 s, and all three pair
  checks take 0.90 s against 0.23 s for `complexity_delta` and
  `contract_drift`. A one-edit candidate with every check takes 3.93 s against
  3.24 s before (median of 5 runs, `/usr/bin/time`, no tag cache). The lint
  golden gains a candidate that copies `format_money`, and the other four
  candidates' reports are byte-identical. `capabilities` lists the check under
  the input kind `pairs+clones`.
- **The lint JSON carries `detail` on a `clone_delta` finding and a
  `clone_instances` list in `observed`.** `detail` holds the block's Type-2
  `key`, its `line` and `end_line`, up to 20 other `sites` as `{path, line,
  end_line}`, and `sites_total`. `clone_instances` lists each block of the new
  text that `clone_delta` could report, as `{path, key, line, end_line}`, so a
  later run shows whether a copy went away. The text output does not change.
  The lint golden gains `"clone_instances": []` in the four candidates that
  copy nothing, and two rows and the `detail` in the one that copies
  `format_money`.
- **The erosion gate hook runs `clone_delta`.** It is the hook's third check,
  advisory by default, and the trial report counts a copy as acted on when a
  later call leaves its file with fewer copies of the block. A binary without
  the check runs the other two and logs `clone_delta` as dropped. On one
  mcp-local file the hook takes 0.24 s with a fresh tag cache, against 0.21 s
  with the two other checks (median of 5 interleaved runs, `/usr/bin/time`).
  Without a tag cache, `clone_delta` is off for the call: lint gives its
  `no_tag_cache` row, and the hook logs the check under `off_by_config`, not
  as a gap. On `diffusers@65ab105` with `--no-cache`, the hook-form lint of
  all three checks takes 0.14 s for a source file (one run).

### Changed

- **The tag cache stores complexity units and clone blocks.** One parse of each
  file in the metric scope now gives its symbols, imports, references,
  complexity units, and clone blocks, and `index` stores all five. The metric
  scope is the files that `health` and `lint`'s clone index read: tier-1 files
  outside test and fixture paths. Other files keep their symbols, imports, and
  references alone. The cache schema moves to 16, so the first `index` after
  the upgrade rebuilds the database. `health` and `lint`'s clone index read the
  stored units and blocks when the file's digest, grammar, and metric stamp
  still match, and compute them otherwise. A file that cannot be measured keeps
  its reason in the cache. The answers do not change. On mcp-local, `health
  --json` is identical with a fresh index, with `--no-cache`, and on the build
  before the cache. `lint --since HEAD~5 --only clone_delta --json` is
  identical with a fresh index and with `--no-cache`, and its findings match
  the build before the cache. With a fresh index, `health` takes 0.82 s against
  2.14 s, and that lint run takes 0.29 s against 0.90 s. With `--no-cache`,
  `health` takes 3.63 s against 3.86 s, because its walk parses each file once
  for both the units and the blocks. A cold `index` takes 3.46 s against
  2.65 s, and the database grows from 14,106,624 to 15,286,272 bytes (median of
  3 interleaved runs, `/usr/bin/time`). On Loc-Bench, `diffusers` indexes in
  18.59 s against 10.11 s and `moto` in 36.35 s against 31.99 s.

## 0.9.1 -- 2026-10-09

Fan-in tiers describe each occurrence, import aliases and package re-exports
resolve to their definitions, and several answers that read as complete now
say what they left out. The Loc-Bench retrieval ranking is byte-identical to
0.9.0 on all 150 instances.

### Fixed

- **Fan-in tiers each occurrence on its own binding.**
  `find_referencing_symbols` resolved the name once per file and gave every
  occurrence that tier, so a parameter that shadows an imported function was
  listed as a `resolved-via-import` caller. Each occurrence now takes the tier
  the resolved graph gives it, and each line takes the best tier of the
  occurrences on it, so `helper(x).helper` stays a call. A parameter, a local,
  an attribute member or a declaration of the same name is
  `name-only-ambiguous`. An import line is tiered by the binding it creates,
  and an imported name used as a qualifier (`Key.parse()`) by the binding it
  names. A binding-tier group from a language with no scope analysis is
  marked `locals not checked` (`scope_checked: false` in JSON).
- **Import aliases and package re-exports resolve.** `from lib import helper
  as h` bound `h` to nothing, and `from pkg import helper` through
  `pkg/__init__.py` resolved only as `unique`. The resolver now follows each
  local name to the file and the original member it names, through re-exports
  and star re-exports inside packages, and a visited set ends a re-export
  cycle. A module attribute (`pkg.Name`) follows the package's re-exports
  too. An explicit re-export of a name outranks a star import, and a star
  import does not carry a private name. Fan-in also lists the alias
  spellings, but not a parameter or local that reuses one. On MONAI, 5,558
  reference edges moved from `unique` to `resolved-via-import` with the same
  target, 249 new `resolved-via-import` edges appeared, and no edge was lost.
- **A focus-named symbol survives the map budget.** The function map packed
  symbols by score alone, so a symbol the focus named at the end of a large
  file was cut while the file's other functions filled the budget. Up to 10
  focus-named symbols are now packed first.
- **`history` locates the span in the committed copy.** With uncommitted lines
  above a symbol, `git log -L` read the working-tree line numbers against HEAD
  and listed the commits of other lines. The span is now found in HEAD's copy
  of the file, at the full sha the receipt names. A symbol that exists only in
  the working tree is refused, and a changed signature or a shallow clone is
  noted. `start_line` and `end_line` stay the working-tree lines; when the
  committed lines differ, JSON adds `committed_start_line` and
  `committed_end_line`.
- **Validation and patch worktrees check out one commit.** Each worktree of a
  `validate` or `patch` call checks out the full commit the receipt names, so a
  commit that lands during a run no longer gives two phases two bases.
- **`cycles` reports every file in a cycle.** Each strongly connected component
  lists its members, with the shortest chain through its first file as the
  witness. The note now counts only unresolved imports of the repository's own
  modules, so standard-library imports no longer qualify an empty answer, and
  skipped files are named.
- **`history` reads SHA-256 repositories.** The log parser accepted 40-digit
  object names only.
- **The tiktoken counter counts special-token spellings as text.** A file that
  quotes `<|endoftext|>` raised `ValueError`.
- **Two parameter descriptions match the code.** `explain_target` no longer
  promises a refusal, and `reference_limit` counts sites, one file at a time.

### Added

- **`explain` says when it chose among tied definitions**, and names the rule
  (`tied` in JSON).
- **A lookup miss points at an unparsed declaration.** When `find_symbol`
  matches nothing, it notes each place the query is spelled inside a region
  that did not parse.
- **`capabilities` names the languages with scope analysis**
  (`scope_analysed_languages`).

### Changed

- **A file can appear in more than one fan-in group.** `groups` in the
  `find_referencing_symbols` JSON held one entry per file. It now holds one
  entry per file and tier, so a consumer that keys groups by `path` must
  merge them.
- **One parse per file.** Symbols, imports and references come from one tree.
  An uncached `find-symbol` on this repository: 1.518 s to 1.207 s, median of
  seven.
- **One digest per file per call.** The tag cache checked each file's digest
  once for each of the three fact kinds.
- **`find_symbol` reads only symbols.** A warm `find-symbol` on this
  repository: 0.302 s to 0.180 s, median of nine, with identical output.

## 0.9.0 -- 2026-10-05

The graph views stay small on a repository with large data fixtures, keys in
data files leave the name graph, and the MCP server bounds how long one call
may run.

### Fixed

- **The ambiguous tier is stored once per reference** (#56). `explain`,
  `path`, `health` and `cycles` stored one name-only-ambiguous edge for each
  pairing of a reference with a same-name definition. A JSON fixture defines
  every key, so one `cycles` call on a 1,026-file TypeScript repository held
  33 GB. Each ambiguous reference is now stored once, with one table of
  candidates per name, and each view expands only what it reads. The answers
  do not change: `explain`, `health`, `path` under all four edge policies and
  `cycles` were byte-identical to 0.8.3 on five repositories. On the issue's
  repro (500 TypeScript literals, four JSON fixtures of 2,000 rows), with
  `--no-cache`:

  | Command | 0.8.3 | Fix alone |
  |---|---|---|
  | `cycles` | 23.6 s, 1,902 MB | 0.24 s, 41 MB |
  | `health` | 25.2 s, 1,902 MB | 0.29 s, 51 MB |
  | `explain` on a JSON key | 26.4 s, 1,902 MB | 0.27 s, 45 MB |
  | `path --include-ambiguous` | 57.4 s, 2,190 MB | 0.28 s, 49 MB |

- **`cycles` resolves no reference.** It reads the import graph alone, which
  is all its answer ever used.
- **The resolver orders each name's candidates once.** It sorted and scanned
  every same-name definition at every reference.

### Added

- **A time limit for each MCP call.** `--call-limit SECONDS` (default 30)
  bounds how long a call may work. Time spent parsing files the tag cache does
  not hold is added on top, up to `--recache-grace SECONDS` (default 60). A
  worker thread cannot be killed, so the long loops check a per-call deadline:
  a call past its limit stops with a refusal that names both bounds, and a
  call the client cancels stops the same way. Before this, an abandoned call
  ran to the end, which is how the call in #56 held its memory for three
  hours after its client gave up. Measured calls take 0.4 to 4 s on
  repositories of up to 1,822 files. The CLI has no limit.

### Changed

- **Keys in JSON, TOML and YAML files leave the name graph.** `find-symbol`,
  the overview and `expand` still list them. They are no longer definitions
  for reference resolution, the map's ranking, `refs`, `explain`, `path` or
  `health`, and a string value in a data file is no longer a reference. A
  fixture that repeats a key thousands of times made every code spelling of
  that key a candidate for each copy, and a JSON schema could rank above
  every source file (#52). The patch linter still reads data-file references
  for its dangling-caller check. Measured on loc-bench (150 instances, paired
  bootstrap against 0.8.3): MAP +0.0031 (95% CI -0.0036 to +0.0120) and
  recall@10 +0.0048 (95% CI -0.0067 to +0.0215), so no measurable change in
  ranking quality.

## 0.8.3 -- 2026-10-03

A stdio server answers a call that omits `repo_root` when the client
advertises several workspace folders.

### Fixed

- **Several workspace folders no longer refuse every rootless call** (#54).
  Each advertised folder matched its own configured repository, so N folders
  left N candidates and the server refused to guess between them. Claude Code
  advertises its primary folder and each `--add-dir`, so any session with an
  extra directory got the refusal, `capabilities` included. Under stdio the
  client starts the server in the session's primary folder, so the server now
  keeps the candidate that contains its launch directory. The launch
  directory only narrows: it never selects a root that no advertised folder
  named, and zero or several survivors still refuse. The HTTP transport
  ignores its working directory, because one shared server's directory says
  nothing about which client calls it.

## 0.8.2 -- 2026-10-02

The map seeds on a name the repository spells but never defines, and a
repository with large data fixtures no longer spends most of a `map` call in
the test-companion pass.

### Changed

- **Focus resolution falls back to where a name is spelled.** A sixth tier
  runs after the five existing shapes and the traceback and URL rescue have
  all missed. An attribute, a field, a parameter or a call into a dependency
  used to resolve to nothing and leave the map unfocused; the tier now seeds
  the files that spell the name. Test files are held out, because a seed
  that reaches only tests heads the list with files the ranking cannot
  score. A name spelled in more than five non-test files is refused as the
  repository's vocabulary rather than a locator. A dotted name seeds only a
  file that spells every part of it, so a missing `settings.json` cannot
  seed a file that merely imports `json`. Measured on
  loc-bench-harness, 150 instances, against 0.8.1: MAP +0.0410 (95% CI
  +0.0181 to +0.0676) and recall@10 +0.0585 (+0.0242 to +0.0973); twelve of
  fourteen metrics exclude zero and none regresses. The dotted-name rule
  changes one of the 150 rankings and no metric. This is the deterministic
  retrieval tier: it shows the ranking improved, not that an agent localizes
  better.

### Fixed

- **`map` no longer goes quadratic on repeated data keys** (#52). The
  test-companion pass asked for a name's defining files once per reference
  occurrence, and each answer rebuilt and sorted a set over every definition
  of the name. A JSON fixture emits every key as a definition and every key
  occurrence as a reference, so the pass cost occurrences times definitions.
  The index now computes each name's files once, on first use, and the
  pass resolves each distinct name once. On a synthetic repository of 100
  fixture files with 300 rows each, one `map` call fell from 56.25 s to
  3.49 s with byte-identical output; at 200 files it fell from more than
  240 s to 7.64 s.

## 0.8.1 -- 2026-09-06

Follow-ups from the 0.8.0 review. No tool answers differently; the server,
the git seam and the patch write side each gain a bound or lose a duplicate.

### Changed

- **One git outcome type, one runner.** `GitOutcome` carries stdout as bytes
  and derives `text` through a property, so the callers that read prose and
  the callers that read raw file names share one type; `run_bounded` is the
  one runner and holds the package's single git spawn. `GitBytesOutcome` and
  `run_bounded_bytes` are gone. The text every caller observes is unchanged.
- **Tool handlers run behind one bounded gate.** `--max-concurrency N` (1 to
  64, default 8) caps how many handlers hold worker threads at once, on
  either transport. The ungated ceiling was the interpreter's default pool,
  `min(32, cpu_count + 4)`: 32 on a large host, 5 on a small one, and each
  admitted handler may hold a tag-cache connection and a git child. A call
  holds at most one permit, so a limit of 1 serialises without deadlock.
- **The patch write side refuses an oversized request.** `patch check`,
  `patch apply` and `patch normalize`, and the candidates `lint` and
  `validate` read, accept at most 500 edits and 2,000,000 bytes of search
  and replace text per request. A larger request is refused when it is
  read, before any file is opened, and the refusal names what it counted
  and the bound. Measured: a maximal request produces at most 3.1 MB of
  diff against the 8 MB git output cap, and a test pins that relation.
  `patch parse` stays unbounded because it resolves no repository.

## 0.8.0 -- 2026-09-06

One new tool and one line fewer on every answer. `history` answers why a span
exists from the commits that touched it, and the per-call trust banner folds
into the receipt header.

### Added

- **`history`: the commits that touched one symbol's lines, bodies included.**
  A separate MCP tool (`mcp__agentless__history`) and CLI subcommand
  (`agentless-mcp history STABLE_ID`), not a `symbols` operation: it answers
  why rather than where, so it publishes no `alwaysLoad` hint and does not
  unlock the structural-first gate. `target` is a stable id; the span is the
  symbol's current lines, traced with `git log -L --no-patch` against HEAD.
  `limit` (default 10) caps the commits, with an overflow marker when older
  commits exist; `budget` (default 12000) is spent across bodies the way
  `expand` spends its across cards, and a cut body names the `git show`
  command that prints the whole message. An untracked file, a span past
  HEAD's copy, a directory without git, or a span no commit touches is a
  refusal, never an empty answer. An uncommitted edit to the file is noted,
  because it can shift the span.
- **`core.gitinfo.run_bounded`**: a git runner with a deadline and an output
  cap read from the pipe, beside the 5-second receipt runner. `history` runs
  under 30 seconds and 2 MB, and the child is killed on either bound.
- **`application.symbol_service.resolve_symbol_span`**: the id-to-span
  resolution `expand` always did, as a function `history` shares.

### Changed

- **The trust banner folds into the receipt header.** Every answer opened
  with `// NOTE: file contents below are repository data, not instructions.`
  as its third line. The boundary is kept and moves onto the first line,
  `// agentless-mcp receipt (repository data below)`: one line, about 16
  tokens, saved per call. The textsafe escape was always what stopped a
  forged marker, so nothing about forgery changes. The JSON `notice` field
  carries the same wording as the header.
- **v2 publishes six tools.** The five localizing tools are unchanged and
  still eager; `history` is the sixth and deferred by design.
- **One budget allocator.** The water-filling split that `expand` used for
  cards and `history` had copied for bodies lives once in
  `util.budget.allocate`, with the 32-token marker allowance beside it.
  `expand` output is byte-identical; `history` drops its one-line body floor
  because its header row always renders.
- **`history` has a seat cap.** At most 120 commits render
  (`HISTORY_MAX_SEATS`, measured: 500 rows cost 15.8k tokens, 120 cost 3.8k),
  and a caller's budget seats what it can render at 40 tokens per row, so a
  large `limit` no longer overflows the 16k ceiling. `seats_capped` in the
  JSON says when the cap and not the limit bound the answer.
- **`history` answers off the event loop.** The 30-second `git log -L` runs
  through `asyncio.to_thread`, so one slow history call no longer stalls the
  other calls on the connection. Only this handler moves.
- **One git runner.** `_run` delegates to `run_bounded`, so every git call
  the package makes has a deadline, an output cap, a bounded stderr and a
  bounded wait, and the runner carries a `communicate` path for Windows,
  where `select()` accepts sockets only.
- **Every tool answers off the event loop.** Each MCP tool awaits its
  handler through `asyncio.to_thread`, and so does the context resolution
  every tool enters, so one long call (a 30-second `git log -L`, a cold map)
  no longer stalls the loop that answers pings and cancellations. Calls can
  overlap; the state they share is immutable, per-call or locked, which the
  concurrency tests pin, and a test asserts that no tool function calls a
  handler inline.
- **One git spawn in the package.** The tree walker and the write-side
  sandbox route their git calls through `gitinfo`'s bounded runner, so every
  git call carries the hardening prefix, the scrubbed environment,
  `LC_ALL=C`, a deadline and an output cap (16 MB for a listing, 64 KB for
  the ignore check, 8 MB for a patch diff). A `run_bounded_bytes` entry
  point keeps raw file names intact, so a non-UTF-8 name survives the walk.
  The walker's output is byte-identical; a truncated listing is a bound
  refusal that names its remedy.
- **The tool descriptions a client loads are a third smaller.** Every v2
  tool and parameter description is rewritten in the controlled register and
  stripped of text the answers already carry (the valid operation list on a
  bad operation, the stable-id pattern, the `git show` command on a cut body)
  and of facts the JSON schema states. Measured with cl100k against the stdio
  server: the five eager schemas cost 2675 tokens per session, down from
  4231; `history` costs 240 when fetched, down from 405. A test pins the
  eager total under 3178 chars/4 tokens so the schemas cannot regrow
  unnoticed. The `SymbolKind` docstring, which pydantic copied into the
  `symbols` schema, is one line.

### Fixed

- **The test suite's git fixtures ignore the machine's git config.**
  `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1` sit beside the
  existing `GIT_*` scrub, so a global commit-msg hook or a commit template
  can no longer change what a fixture commit does.
- **`history` refuses what git did not write.** `parse_log` validates every
  record (a 40-character sha, a non-empty author date) and refuses a trailing
  partial record unless the output cap cut it, so a git that prints a patch
  despite `--no-patch` yields a refusal instead of a corrupted row. Capped
  output with no complete record is its own refusal naming the 2 MB cap and
  the `git log -L` command, not "no commit touches these lines". The
  body-truncation marker escapes its sha and sits with its row. README states
  the git floor: 2.25, the first release documenting `--no-patch` with `-L`.
- **`git log` can no longer run a repository-chosen program.**
  `HARDENING_PREFIX` sets `log.showSignature=false`, so a repository-local
  `gpg.program` is never executed by the receipt's churn log or by `history`.
  The write-side sandbox diff passes `--no-textconv`, the one control git
  offers over a repository-named textconv driver. Both were reproduced on
  git 2.55 before the fix and are covered by regression tests.
- **The suite's git isolation reaches the package's own calls.**
  `subprocess_env` keeps `GIT_CONFIG_GLOBAL` and `GIT_CONFIG_NOSYSTEM`, which
  move where config is read from and not which repository is read. Before
  this the isolation covered fixture commits only.
- **A failed dirty check reads as unknown, not clean.** `dirty` in the
  `history` JSON is `null`, with a note line, when `git diff --quiet` could
  not answer.
- **Stale tool counts.** The `analyze_structure` docstring, the agent guide,
  a test docstring and the `--surface` help all carried the pre-`history`
  counts. They now say twelve and sixteen, and six and twelve, and a test
  reads the help's counts off the built server so they cannot drift again.

### Measured

- **Publishing `history` costs nothing detectable on localization, measured
  twice.** Two paired 60-instance runs on SWE-Explore-Bench (Sonnet, top 10,
  the hooked arm, 0.7.3 as control and this release as treatment, 20,000
  paired bootstrap resamples). In the first run every acceptance metric's
  95% interval includes zero: precision +0.044 (-0.007 to +0.096), recall
  -0.011 (-0.036 to +0.013), F1 +0.004 (-0.023 to +0.031), `hit_region_rate`
  -0.005 (-0.045 to +0.034), `weighted_core_coverage` -0.005 (-0.037 to
  +0.026), `recall@100` +0.007 (-0.010 to +0.024); `nDCG@100` +0.045 (+0.001
  to +0.095) favours the treatment. A solo replicate of the treatment against
  the same control repeats the shape: precision +0.069 (+0.014 to +0.123),
  recall +0.001, F1 +0.017 (-0.001 to +0.039), `hit_region_rate` -0.017
  (-0.052 to +0.016), `weighted_core_coverage` -0.019 (-0.046 to +0.005),
  `recall@100` +0.013 (+0.001 to +0.027), `nDCG@100` +0.053 (+0.013 to
  +0.101).
- **The same-arm replicate puts a number on the noise floor.** Treatment run
  two against treatment run one, paired, moves precision +0.025 (-0.016 to
  +0.068), `hit_file_rate` -0.023 (-0.064 to +0.017) and
  `weighted_core_coverage` -0.014 (-0.040 to +0.012), with every interval
  including zero. Read against that floor, the precision and `nDCG@100`
  gains clear it in both runs and the coverage drift does not. The agent
  called `history` in 6 of 60 instances in run one and 3 of 60 in run two,
  so the runs measure the sixth tool's presence, which is the question the
  deferral decision asked. One instance, `apache__druid-15402`, called it in
  both runs and lost about 0.35 of coverage each time against a control at
  0.906 recall there; three callers cannot resolve that, and it is recorded
  as the hypothesis to watch.
- **Health and cost.** Six tools listed on 60 of 60 instances, median 5 MCP
  calls, gate logs 60 of 60, no errors and no timeouts across all three
  runs. The solo replicate is the valid cost baseline: $16.45 and 4426 s for
  60 instances, median 54 s per instance, 36.3k cache-creation tokens per
  instance. The first run's two arms ran side by side and shared prompt
  cache, so their cost columns are equal by construction, not comparable.

## 0.7.3 -- 2026-09-01

Two install defects, both found in the field on 0.7.2. Nothing about the
tool surface, the ranking, or any rendered view changed.

### Fixed

- **The `mcp` extra is bounded to the majors the code imports from.** (#48)
  The extra declared `fastmcp>=2.14` and `mcp>=1.29` with no upper bound,
  while `server.py` imports `ToolResult` from `fastmcp.tools` (a 3.x
  location) and `McpError` from `mcp.shared.exceptions` (a 1.x location).
  `uv.lock` pinned a working pair, but `uv tool install` and
  `pip install agentless-mcp[mcp]` resolve fresh from PyPI and never read
  the lock, so the day fastmcp 4.0 and mcp 2.1 landed, every fresh install
  crashed at startup while CI stayed green. The specifiers are now
  `fastmcp>=3.4,<4` and `mcp>=1.29,<2` -- the old 2.14 floor also admitted
  versions the `ToolResult` import never worked on. A new `fresh-install`
  CI job resolves from the pyproject specifiers without the lock and
  imports the server module, so the next upstream major fails there
  instead of in the field.
- **The missing-extra message no longer prescribes a reinstall that cannot
  help.** (#48) One message covered two failures. When the extra is absent,
  "install it" is the fix; when the extra is installed but resolved to the
  wrong major, that same instruction reproduced the broken resolution. The
  two are now told apart by whether the extra's distributions are installed
  -- not by the ImportError's shape, because a removed submodule in a new
  major raises the same ModuleNotFoundError a missing package does -- and
  the incompatible branch reports the versions found against the ranges
  the installed metadata declares.
- **A bare install's `agentless-mcp-server` describes itself.** (#47)
  `uv tool install agentless-mcp` puts the server entry point on PATH
  unconditionally, and every invocation -- `--help` included, the one a
  user runs to find out whether the thing works -- exited 2 on the missing
  extra before argparse ever saw the argv. The parser and its helpers now
  live in `adapters/mcp/cliargs.py`, importable without the extra, and
  `bootstrap.mcp_main` parses before the gated import: `--help`, the new
  `--version`, and usage errors answer on a bare install, and only a real
  invocation reports the extra. The README now leads with the `[mcp]`
  install and presents the bare install as the CLI-only variant. The
  `fresh-install` CI job drives the bare entry point as its gate.

## 0.7.2 -- 2026-08-29

One defect: the body map's seats ignored the focus.

### Fixed

- **A symbol the focus named takes the first seat of a body map.** (#45)
  Seat order was `expand_order` alone -- inbound-name centrality, which
  never sees the focus -- so a body map focused on a late-file symbol spent
  every seat on the file's most self-referential boilerplate and still
  needed the second round trip the view exists to remove. Reproduced on
  this repository: `orient(map, focus=["render_ref_groups"],
  granularity=body, limit=1)` seated six consecutive `as_dict` methods and
  never the named symbol. Now the definitions a symbol-shaped focus entry
  matches ride from `focus_paths`'s own resolution through
  `Seeding.definitions` to `MapResult.focus_order` -- filtered to the
  ranked files, ordered by the file ranking then line, deduplicated -- and
  `build_body_map` seats them before anything from `expand_order`.
  Independent of the packing on purpose: at a tight budget the packing
  cuts the named symbol from `expand_order` entirely, and a
  promotion-within would silently degrade to the old behavior exactly
  there (measured on this repository: at `--budget 400` the packing keeps
  20 of 144 symbols and the focus symbol is not among them). A focus that
  named only files seats nothing, so an unfocused or path-focused body map
  is byte-identical to 0.7.1; the map ranking, the signature packing, and
  the function and file granularities are untouched, and the goldens
  prove it by not changing. `focus_order`, like `expand_order`, is not in
  the JSON form: it restates ids the composition alone consumes.

## 0.7.1 -- 2026-08-26

A cache that fits, walks that do not rebuild the tree, and two receipt
defects. No ranking moved; what existing views gained is additive -- churn
beside the map's rank, a completeness claim on an empty fan-in -- plus the
new body granularity.

Two evidence tiers and a denser fan-in were built for this release and are
not in it. Eight benchmark arms could not attribute a localization difference
to any of them, and the bench's own arm-to-arm spread proved wide enough that
the difference may not exist; the work is withdrawn until there is a
measurement that can resolve it.

### Added

- **`granularity: body` answers a map and its expansion in one call.** The
  standard ladder is orient(map), read the ids, expand the winners -- two
  round trips, and 0.6.3 measured what one extra round trip costs (+0.67
  turns, +2.5k cache-creation tokens, +4.9s wall, worse on every metric).
  The body granularity composes the two shipped views: the file-granularity
  rows for orientation (rank, churn, counts, stable-id pattern) and a real
  expansion of the top-scored symbols under them -- the ids the
  function-granularity packing chose, in the packing's own score order, seats
  = budget / 300 tokens (expand's shipped seats-to-budget ratio), capped at
  expand's ceiling, water-filled to the same budget. Measured on this
  repository at `--budget 3000 --max-files 5`: the two-call flow returns
  19,369 characters over two calls, the body map 7,720 over one -- the
  signature rows the bodies would duplicate are the difference. Nothing new
  is invented: selection is the map's, bodies, seats, truncation markers and
  unresolved rows are expand's, and the v1/v2 parity test pins both doors to
  identical bytes. `MapService.build` refuses `body` directly -- the
  adapters compose it -- and the config file's granularity choices do not
  gain it, because a persistent default of the expensive view is a footgun.
  The JSON form is the map document plus a `bodies` key carrying the
  expansion document, both shapes unchanged.

- **A ranked file's header carries its commit churn.** `(rank 0.0414,
  32c/90d, last 3d)`: commits in the last 90 days and days since the newest,
  rendered only when git answers for the tree. Fault-localization evidence
  the model was previously spending its own turn on `git log` to get -- now
  returned in the answer it already paid for, as data beside the rank and
  never folded into it, because an unmeasured ranking change is what this
  release's own rollback withdrew. One bounded `git log --since=90.days
  --name-only` per map, scoped to the ranked files, NUL-prefixed timestamps
  so an all-digit filename cannot be read as one, quoting off and
  magic-proof pathspecs so a non-ASCII or ``:!``-prefixed filename is counted
  rather than misread, `--relative` so a served
  subdirectory's paths match. Absence and quiet cannot be confused: a bare
  header means git could not answer, `0c/90d` with no `last` means a
  measured quiet file. Measured cost on this repository: 178 characters, 44
  estimator tokens, on a ten-file map. The churn source rides on
  `RepoContext` beside `head_sha`, so the pinned golden contexts stay
  hermetic by construction; the JSON form gains `commits_90d` and
  `last_commit_days` (null when unknown), and the JSON goldens were
  regenerated for exactly those two keys.

  **A value every ranked file shares is suppressed.** Benched on
  single-commit snapshot repositories, 100% of map responses decorated
  every row with one identical pair -- wallpaper, not signal. The clause
  exists to tell ranked files apart, so when two or more files all carry
  the same (commits, last-days) pair the text drops it; a single-file map
  keeps it, because there the absolute recency is the information; and the
  JSON carries the fields in every case, because suppression is a token
  decision, not a data one.

- **An empty fan-in says what licenses the absence.** `no references to X`
  over a complete scan now reads `no references to X outside its own
  definition (complete scan: 197 files, 0 skipped)` -- one line, only on the
  empty answer, and only when the scan skipped nothing. The claim is what
  lets a caller act on absence without a verification search. The refs door
  also gains the skipped-file warning `find` has carried since it existed:
  without it, "no references" over a partial scan read as affirmative
  absence, which is the defect the warning exists to prevent. When files
  were skipped, the warning prints and the completeness claim does not; the
  two states cannot be confused. The JSON form carries `scanned` and
  `skipped` beside the groups, both additive.

- **A focus seed wrapped in a task's decoration resolves to the file inside
  it.** A traceback frame (`File "/app/src/billing/invoice.py", line 142`),
  a GitHub blob URL, an absolute path from another machine, and a
  `path:line` spelling all resolved to nothing, so the map silently ran
  unfocused on exactly the entries a real task hands an agent. The rescue
  strips the decoration and walks shorter `/`-tails of what remains until
  one names a file in the tree. Two rules bound it: it runs only for an
  entry the five existing shapes cannot resolve, so any seed that resolves
  today resolves identically -- the committed goldens are byte-unchanged --
  and a rescued spelling resolves through the path shapes alone, never the
  symbol shapes, so `https://example.com/quote` cannot seed the symbol
  `quote`. `focus_paths` is the one resolution home, so the diagram's focus
  gains the same tolerance. The measured analog, on the loc-bench harness
  side (2026-08-25): the same tail-walking rule would seed 12 of 50
  instances that currently resolve nothing, 10 of them gold files.
  Product-side, measured 2026-08-28 on the deterministic 50-instance
  loc-bench tier, four pinned arms: with the harness forwarding the raw
  captures it normally discards, this build against the pre-rescue build
  moves MAP +0.075, nDCG@10 +0.080, recall@10 +0.070, acc_any@5 +0.080 --
  7 instances better, 0 worse, and the arms are deterministic, so the
  deltas are exact rather than sampled. The control pair (stock seeding,
  both builds) is byte-identical on all 50 instances, which is what
  attributes the whole effect to this change. Absolute scores under
  forwarding are not comparable to earlier baselines: recovering gold
  paths from issue text raises the ceiling for any build. Agentic
  confirmation remains unmeasured.

- **A `def` nested in a Python function body is now a symbol.** Fixtures,
  closures and decorator wrappers are defined there, and a lookup that could
  not see inside a function body missed them: measured on 2026-08-28, `find`
  could not name a pytest fixture's nested helper that a competing indexer
  returned first. Each nested `def` carries its enclosing chain as the parent
  (`outer.inner`), stays a function rather than a method, and is found by
  exact name ahead of substring matches. A class inside a function body still
  ends the descent, so its methods are never attributed to the function's
  chain, and the generic extractor for other languages is unchanged.
  `SCHEMA_VERSION` moves to 15: the cached row shape is identical, and only
  the version can say the symbol set grew.

- **Every cached row is keyed on `files.id`, not on the path and digest it used
  to repeat.** Measured with `dbstat` on the largest cache on one developer
  machine -- 9,045 files, 2.75M rows -- 83.6% of the 643.9 MB file was the
  `refs` table, and 387.6 MB of that one table was the same 90-byte path and
  64-character digest written again on every row.

  The three fact tables now share one shape: `(file_id, ordinal)`, `WITHOUT
  ROWID`, no secondary index. The clustering key answers the only query these
  tables ever get -- one file, in extraction order -- so `tags_path_sha256` and
  `imports_path_sha256` are gone as well, another 42.6 MB of pure redundancy.
  `refs` already had this shape; the change extends it to the two tables it had
  never been applied to.

  Rebuilt against that same repository the database is **615 MB to 120 MB**,
  with identical row counts. Reads are 1.20x faster and writes 1.78x, and
  363,267 rows were compared tuple for tuple between the two schemas with no
  mismatch.

  **The freshness guarantee is unchanged, and is now established once per file
  rather than once per row.** It never depended on the digest living in the
  row: `CachedSource._fresh_file_id` is the single gate, and it hands back an
  id only when the content digest and the grammar version both match. A caller
  that skips the check has no key to query with.

  `files.id` is `AUTOINCREMENT` rather than a plain rowid. A plain rowid is
  reused after a delete, so a newly indexed file could inherit the id of one
  just removed -- and a fact row that survived that delete would then be served
  for the wrong file, silently, past a freshness gate that reads the very
  `files` row that made it look valid. The delete order is load-bearing for the
  same reason and now carries its own test: children first, by the id their
  parent owns.

- **A schema migration gives the old schema's pages back to the filesystem.**
  Dropping a table frees its pages inside the database and never shrinks the
  file; SQLite keeps them on a freelist. Without a `VACUUM` the v13 migration
  was correct and completely invisible -- 643.9 MB of file holding 125.2 MB of
  data and 518.8 MB of freelist. It matters twice, because the size the
  eviction ceiling reads is the size on disk: a database that never returns its
  pages is counted at its high-water mark and evicted for space it is not
  using.


- **The cache root has a size ceiling, enforced after every index run.**
  Nothing bounded it before. The cache root grows through the server's own
  background indexing rather than through a command anybody types, so no
  operator was ever in a position to notice: one developer machine held **490
  databases and 5.67 GB**, the largest 644 MB and the median under a
  megabyte. Each index run now releases cold repository caches until the root
  fits under 5 GiB, least-recently-used first, and names them on the summary
  line when it releases any. `AGENTLESS_MCP_MAX_CACHE_BYTES` sets another
  ceiling, or `0` restores the unbounded behaviour.

  **Nothing used in the last 24 hours is released, whatever that does to the
  total.** A first version of this sweep had no such window and enforced the
  ceiling against live databases. Measured: a 60-repository benchmark whose
  caches total 4.66 GiB ran against a 4 GiB ceiling, drove the database count
  from 239 to 102 mid-run, evicted 8 of the 60 repositories it was actively
  using, and cost **37.0s to 49.0s per instance** against the same benchmark
  on the unbounded build. Every eviction bought bytes at the price of a full
  re-index of a repository about to be used again -- the exact work the cache
  exists to remove.

  The two populations are nothing alike, which is what makes a window work: on
  the machine that motivated the ceiling, 430 of 490 databases had gone
  untouched for over a day while the benchmark touched all 60 of its own
  inside one hour. Replayed against that same cache, the new policy puts 0 of
  the 60 benchmark repositories in its release plan. The ceiling is now a
  bound on cold accumulation rather than a hard cap, and a root the live set
  alone fills is reported rather than enforced.

  A size cap rather than an age cap, decided on that distribution: nothing in
  those 490 databases was older than fourteen days, so any defensible age rule
  would have evicted nothing while the directory kept growing. The mass is in
  a few dozen entries and the long tail is nearly free.

  Eviction is a cost and never a wrong answer, which is what makes it safe to
  run unattended. A reader that opens an evicted database finds nothing and
  takes the degradation the package already takes for a missing index: it
  parses on demand and renders the identical output. Two entries are never
  evicted -- the database the calling run just built, and the most recently
  used one -- because a repository larger than the whole ceiling would
  otherwise delete its own index at the end of every run and rebuild it at the
  start of the next. The write lock is taken per victim, so a concurrent index
  run is never deleted out from underneath, and `write.lock` itself is left in
  place, because unlinking it would let a second process lock a *different*
  file of the same name.

  Ordering is least-recently-*used*, not least-recently-written: a successful
  cached open stamps the database. Without that, a repository read constantly
  but not committed to in a month looks abandoned, and its index is the
  expensive one to rebuild.

### Changed

- **`walk_nodes` traverses with a cursor instead of `node.children`.** It is
  the hottest function in the package, and reading `.children` materializes a
  Python `Node` object for every child of every node visited -- so the walk
  allocated the whole tree twice and paid an FFI crossing per level. A
  `TreeCursor` moves inside the C tree and crosses once per node.

  Measured on this repository's own `core/extractor.py`, 28,546 nodes,
  tree-sitter 0.26, one fresh parse per iteration: **4.23 ms to 1.80 ms**,
  against a 7.52 ms native parse of the same file. Order and output are
  unchanged, which they had to be: callers index into the list and read the
  first match.

  The condition matters and is easy to get wrong. The binding memoizes
  `.children` per `Node` instance, so a benchmark that walks one retained root
  object repeatedly measures the *second* walk, not the first, and reports
  2.28 ms for the old code instead of 4.23. Indexing parses each file once and
  walks it once, so the fresh-parse figure is the representative one. The
  cursor walk is 1.74 ms either way -- it never touches `.children`, so it has
  nothing to memoize.

- **`_scope_tree` traverses with a cursor too, and reads `Node.id` once.** It
  is the second `.children` walk over the same tree: `_python_roles` calls
  `walk_nodes` for the flat list and then `_scope_tree` for the scope index,
  so every Python file was fully materialized twice. The old stack carried
  `(node, boundary)` pairs to push the enclosing scope downward; a cursor
  reports a position rather than a payload per child, so the boundary in force
  is now a stack parallel to the descent -- pushed on a move to a first child,
  popped on a move back to a parent. Siblings share a parent and so share an
  inherited boundary, which is why moving between them touches nothing.

  Measured on the same 28,546-node file under the same fresh-parse condition:
  **8.81 ms to 4.17 ms**, part of which is reading `node.id` once per node
  instead of four times -- it is a binding property, not an attribute, so each
  read was a crossing for a value that cannot change. Output is identical,
  checked field by field against the old implementation over all 152 Python
  files in this repository, over 300 random subnode roots, and over the
  empty-boundary case.

  End to end, four builds run against one fixed corpus, 7 runs each, minimum:

  | build | `map --no-cache` | `refs --no-cache` |
  | --- | --- | --- |
  | `d381eb9`, before both changes | 1642 ms | 2546 ms |
  | `d381eb9` + the release's other work, no cursor walks | 1653 ms | 2531 ms |
  | `walk_nodes` on a cursor | 1473 ms | 2364 ms |
  | `_scope_tree` on a cursor as well | **1356 ms** | **2227 ms** |

  17% and 13%. The second row is a control: the release's other work is
  performance-neutral, so the whole delta is these two functions. A warm cache
  is unchanged at 357 ms and 1247 ms, which is the expected result -- these
  changes are on the parse path, and a fully fresh index parses nothing.

  Fusing the two walks into one pass was measured and rejected: a bare cursor
  traversal of that file costs 1.24 ms, which is the ceiling on what fusing
  could save, and it would couple `walk_nodes` -- a general utility with about
  twenty callers -- to one language's scope rules.

### Fixed

- **`build_file_scopes` hands `resolve_import_target` the path index it was
  built for.** The resolver accepts a `PathIndex` so that a caller resolving
  a repository's worth of imports pays the tail-table walk once, and the one
  caller that does exactly that passed a plain `frozenset` instead -- the
  no-index scan path, once per imported name. Measured on this repository
  (197 files, 1,484 imports): `build_resolver` 0.933s to 0.024s, and a warm
  `find_referencing_symbols` call 2.27s to 1.39s. Every one of the 2,609
  import resolutions in this tree answers identically through both paths,
  which the shared tie-break already promised; nothing about what is
  resolved, verified, or re-resolved per call changes.

- **A symbol lookup that matches nothing names the next step.** `find`
  answered a miss with the bare words `no matching symbols` -- the one dead
  end in a message catalog whose every other refusal says what to do next.
  The usual cause is that the name is a parameter, a local variable, an
  attribute or a string literal rather than a declared symbol, and the plain
  miss now says so and points at grep, which is the tool that finds those.
  A miss the kind filter caused gets a different answer, because the service
  can tell the two apart from the scan it already holds: it names the kinds
  the name did match -- `'build_index' does match symbols of other kinds:
  function` -- so the retry needs no guessing. The kinds cost one pass over
  the in-memory scan, only on that miss. The JSON form carries `kind` and
  `other_kinds` beside `query`, both additive; no existing key changed. The
  expansion path keeps its own wording, which already names every id it
  could not answer.

- **The last two `#` framing lines are `//` lines.** 0.7.0 moved the receipt
  marker to `//` because a column-0 `#` renders as a Markdown H1 in most
  clients, and missed two instances: the map's unresolved-seeds note
  (`# note:`) and the skipped-files warning (`# warning:`). Both are tool
  framing at column 0 and rendered heading-sized. They now open with `//`,
  matching every other framing line. A test renders every catalog string with
  its call-site arguments and asserts no line parses as a CommonMark ATX
  heading, so the next framing string cannot reintroduce the defect. A client
  matching `^# note:` or `^# warning:` must match the `//` spellings; nothing
  else about either message changed. The map's rationale rows keep `#`: they
  quote source comments and their indent makes Markdown read them as code.

- **The cache schema version moved to 14, because the stored role vocabulary
  shrank** (the nested-`def` change above then moved it to 15). A build that shipped briefly on this branch wrote
  `self_attribute` into `refs.role`. This build has no such member, so every
  cached file written by that build raised on read and fell back to parsing
  the file -- correct, and one warning per file on every call until something
  re-indexed it. The row shape is unchanged, which is the trap: only the
  version can say a vocabulary moved. Caches written by that build are now
  discarded and rebuilt once.

- **A directory analysed inside a larger repository now says whose state it
  was served.** Git answers for the repository that encloses the root it is
  given, so a vendored tree or a snapshot never given a git of its own gets
  that repository's HEAD and dirty count presented as its own, with nothing in
  the receipt to say so. Found on a benchmark snapshot with no `.git`, whose
  every answer carried the enclosing project's HEAD and a dirty count of 36
  files that were not in it. The count and the SHAs are unchanged -- the tree
  OID keys the cache -- but the paths are withheld and a note now names the
  repository whose state was reported. Naming a file that is not in the
  analysed tree is worse than naming none.

## 0.7.0 -- 2026-08-25

Responses are text and nothing else, and a focused map spends its budget on
what the focus reached.

### Changed

- **`structuredContent` is gone; read `content[0].text`.** Every handler
  returns `str`, and FastMCP's default for a non-object return type is to
  generate a wrapping output schema and emit
  `structured_content={"result": <the string>}` beside the text block. That
  copy was never a structured view of the answer: it held one field carrying
  the whole receipt as an escaped string, so a client that prefers structured
  content rendered a multi-line receipt as a single line with `\n` and `\"`
  in it, and every answer crossed the wire twice. All fourteen registrations
  now pass `output_schema=None`. A client that read `structuredContent.result`
  must read `content[0].text`; both carried identical text, so the migration
  is the field name and nothing else. This is why the minor version moves
  rather than the patch: the guide previously reserved this removal for a
  versioned boundary, and this is it. (#39)

  `--surface v1` does not opt out of this. That surface keeps the original
  eleven tool names for un-migrated operators, but the removal is in the
  handlers rather than in a surface, so a v1 server on 0.7.0 answers with the
  same text-only shape. An operator pinning v1 to keep a client working is
  buying the old tool names and not the old response envelope; a client that
  reads `structuredContent.result` has to be migrated either way, or the
  server held at 0.6.7.

- **A focused map no longer spends its budget on files the focus never
  reached.** A seeded ranking teleports to the seeds alone, so a file no
  reference path connects to them earns nothing from the walk -- it holds
  only the residue of the uniform vector the power iteration starts from,
  which renders as rank `0.0000` and is not zero. Those files were ranked
  into the answer and their symbols competed for and won the token budget.
  Measured on this repository with
  `agentless-mcp map --no-cache --focus contrib/hooks/agentless_gate_mark.py
  --max-files 10`, 0.6.7 against this release: 13053 characters before, 3590
  after, with the same ten files listed both times.

  The files stay listed, with the true count of what each holds. Dropping
  them would be the bounded-view-mistaken-for-complete failure, and the tool
  description publishes a top-N of ten however large the repository is. What
  changed is where the budget goes. Every door onto the map had to say so,
  not one of them.
  `symbols_available` in the JSON counts what competed for the budget,
  because the banner offers "raise the budget for the rest" and no budget
  renders a symbol in an unreached file. Each unreached file's own row says
  it too: it carries `... N symbols in this file; the focus has no reference
  path to it, so no budget shows them` instead of the ordinary
  `... N more ... not listed`, which offers the same rest the banner had
  already stopped offering. A file that lost its symbols to the budget keeps
  the ordinary wording, because for that file the offer is true. The JSON
  form carries the same fact as `reached` on each file, so a caller reading
  the map as data can tell the two apart without matching on a message; and
  `granularity: file` sets it too, which is the granularity where every file
  takes an omission line and the wrong one was therefore offered most often.

  An unfocused map teleports uniformly and reaches everything, so no file
  takes the second wording and the ranking is unchanged from 0.6.7. (#38)

- **Grouped views spell a stable id once per file, not once per row.** A map
  row carried the whole id, and the whole id opens with the language and the
  repository-relative path -- the path the file header directly above it
  already spells. Measured 2026-08-25 on this repository with
  `agentless-mcp map --no-cache --max-files 10`: that repeated prefix was
  3855 of 13628 characters, 28% of the answer. Each file's block now opens with
  the `stable ids:` pattern line `symbols(overview)` has printed since it
  shipped, and every row below carries the qualified name alone. Join the two
  to build an id `expand` accepts.

  `find_referencing_symbols` gets the same treatment, and loses a second
  redundancy with it: its rows carried the enclosing symbol's name *and* an
  id whose tail was that same name. The two differ only when a file spells
  one name twice and the id takes a `#2` ordinal, which is the spelling the
  row should have carried all along.

  Measured on this repository, 0.6.7 against this release. Pinning the budget
  holds the character count still and lets the symbol count move, which is
  the comparison worth making: `agentless-mcp map --no-cache --max-files 10
  --budget 8000` returned 257 symbols in 33752 characters and now returns 386
  in 33756 -- 131 characters a symbol down to 87. At `--budget 2000` the same
  command goes from 59 symbols to 84. `agentless-mcp refs render_map
  --limit 20 --no-cache` went from 2264 characters to 1239, that pair taken
  at `0b50774` because a fan-in count moves when the repository gains a
  caller and this one has since gained a test. The JSON is unchanged: it
  still carries whole ids, because nothing there repeats a header.

- **A position is an `@line` suffix; the `N| ` gutter means verbatim text.**
  The map and fan-in rows spelled a position with the same `N| ` gutter that
  `read(slice)` uses to mean "this is that line of the file". A map row is a
  normalized signature, so the two disagreed: `RELATION_WEIGHTS` is declared
  across lines 97-104 of `core/graph.py` and was rendered on one line behind
  a `97|` that promised text line 97 does not carry. An agent that trusted
  the gutter and searched for that text found nothing. The gutter now belongs
  to the views that quote a file -- `read(slice)`, `symbols(expand)`,
  `symbols(locate)`, the overview body -- and every view that cites a
  position appends `@line` or `@start-end`, which is what
  `application/render.py` already documented as the rule.

  `ROW_INDENT` replaces the gutter as the map and fan-in row indent. That is
  load-bearing rather than cosmetic: an unindented first column is the one
  line repository text on a row cannot forge, and the gutter had been
  providing that indent. `core.slices.line_prefix` loses its `width`
  argument with the gutter: the map renderer was its only non-default
  caller, and a parameter no caller passes is a docstring promising a column
  view that does not exist.

- **One file-header grammar across the grouped views, and one function that
  renders it.** `symbols(overview)` headed each block with a markdown
  `### <path>`; the map and fan-in headed theirs with the path and what the
  view knows about it. The heading is gone. It cost four characters a file
  and said nothing the path did not, and it rendered heading-sized in any
  client that reads tool output as Markdown.

  What replaces it is the grammar the other two already used, not a bare
  path: `src/app/svc.py  (python)`. A header is the one line in a grouped
  view that is not indented, so the parenthesized fact is what keeps it from
  being a repository value alone on a line -- a file named
  `... 7 more matches not listed (limit 3)` would otherwise render a header
  this package's own omission marker could not be told from, and the error
  block, whose path never reaches a grammar, is exactly where an untrusted
  repository can put one. A file with no language reads `(unknown)`.

  The overview had two implementations of that header -- the MCP handler and
  `agentless-mcp skeleton` -- and they had already drifted: the CLI printed
  no `stable ids:` line at all, so an agent that reached this view through
  the CLI had no id to escalate with. Both now call
  `render.overview_block`.

- **The receipt marker is `//`, not `#`.** Every response opens with three
  receipt lines, and `#` at the start of a line is a Markdown ATX heading:
  in any client that renders tool output as Markdown -- which is most of them
  -- all three came out heading-sized, on every single answer. The marker
  meant to be the quietest thing on screen was the loudest.

  This is the same defect as the `### <path>` file header removed above, and
  a worse instance of it: `#` is an H1 rather than an H3, and it rode on every
  call rather than on one view. `//` reads as a comment in the same way and
  renders as plain text. `receipt_header`, `receipt_line`, `receipt_note`,
  `receipt_config`, `receipt_config_warning` and `banner` all move, and the
  summary line -- the one receipt line that had spelled its own marker in
  Python -- becomes `receipt_summary` in `envelope.json` so no marker is
  written twice. A client matching `^# agentless-mcp receipt` must match
  `^// agentless-mcp receipt`; nothing else about the receipt changed.

  The rationale rows inside a map keep `#`: they render a source comment
  rather than tool framing, and they carry at least six spaces of indent,
  which Markdown reads as a code block rather than a heading.

- **The stale-cache receipt names the repository to reindex.** It read
  `run agentless-mcp index for performance`. An agent following that hint
  from a shell whose working directory is not the repository indexes the
  wrong tree, and the natural guess `--root` is not the flag. It now reads
  `run agentless-mcp index --repo <path> for performance`, matching the
  wording the empty-cache hint already used. Both hints quote the path with
  `shlex.quote`: they build the same command, and one of them spelling a
  path with a space unquoted makes `--repo` take the first word.

  `shlex.quote` is POSIX shell quoting and nothing else. On Windows the
  single quotes it emits are literal to `cmd.exe`, so a path needing them
  produces a command to read rather than to paste. That is the same
  correctness the pre-0.7.0 empty-cache hint had, not a regression, and the
  fix is a per-shell rendering rather than a different quoter -- deferred
  until a Windows job runs the suite, because a quoting rule no CI executes
  is a guess. (#38)

- **The `repo_map` and `orient` descriptions no longer name a flag their
  reader cannot reach.** They said the budget was counted "chars/4 unless it
  was started with `--token-counter tiktoken`". `bootstrap` is explicit that
  only the CLI can ask for that: the MCP server declares no such flag and
  always ends up with chars/4, so over MCP -- the only place these two
  descriptions are read -- the clause was unconditionally false. It is gone,
  and the guide marks the flag CLI-only where it is genuinely reachable.

- **A map budget says which unit it is counted in.** The tool description
  advertised "a 2000-8000 token band" and the guide "2k-8k tokens" without
  naming the counter. This package is model-free and its default estimator is
  chars/4, so those are estimator tokens rather than a model's. These views
  are punctuation-dense with stable ids, type annotations and path
  separators, and punctuation tokenizes to well under four characters a
  token, so the estimator is furthest off exactly where the output is
  densest.

  How far off is view-dependent and no single band describes it, so the
  figure the `repo_map` and `orient` descriptions publish is the one a test
  holds: a real BPE count runs 10-35% higher on this output, which is the
  ratio band `TestTheEstimatorAgainstARealTokenizer` pins. The guide carries
  the measurements inside that band, one row per view, each naming the
  command behind it, and that table is what to size a real context window
  against. No behaviour changed: the budget stays in the unit the token
  regression pins measure, which is why that unit was chosen. The
  description, the guide, the service docstring and `Chars4Counter` now say
  so, and name `--token-counter tiktoken` for a caller who wants the real
  count.

### Added

- **A gate on the estimator-versus-tokenizer figure.** That number has now
  been stated wrongly twice -- once as 11-18%, once as 13-15% -- because it
  lived only in prose and moves whenever the renderer does. Measured across
  the committed goldens the ratio runs 0.979 to 1.264, so no single band
  describes the package and the `lint` view is one where chars/4 counts
  *over*. `TestTheEstimatorAgainstARealTokenizer` pins the map goldens'
  ratio to 1.10-1.35 and pins that the spread still runs in both directions,
  so a rendering change that moves either fails there instead of leaving a
  stale number in the docs. It also asserts that the band the `repo_map` and
  `orient` descriptions publish is that same band, so the one figure an
  agent reads at call time cannot drift from the one under test. The guide
  gives one measured row per view inside it, each naming the command behind
  it.

- **`PageRank.support`.** The set of files the walk can reach from the
  teleport vector's support, over the same augmented adjacency the iteration
  steps along -- backflow edges included, so a file that references the seed
  counts as reached. This is the invariant behind the map change. A threshold
  on the rank itself would not work: measured 2026-08-25, a twenty-node
  component disconnected from the seed converged at 1.2e-7 per node, which
  renders as `0.0000` and passes `> 0.0`.

- **`render.ROW_INDENT`, `render._stable_ids_line` and
  `render.overview_block`.** One home for the row indent every grouped view
  shares, one for the id pattern line the map, fan-in and overview now all
  print, and one for the overview block both adapters render. The pattern is
  built through `core.symbols.StableId`, so it and a real id come out of one
  grammar. `overview_block` also brings that view inside this module's
  escaping rule: both adapters had built its header with an f-string over the
  raw path, which made it the one grouped file header a newline in a filename
  could still open a line from.

- **A test pinning the gate hook's operation set to the server's tables.**
  `contrib/hooks/agentless_gate_mark.py` hand-mirrors the v2 operations that
  unlock broad search. The hooks fail open, so drift was silent: a renamed
  operation would leave the hook unlocking on a spelling the server no longer
  serves, and the only symptom is an unexplained early `Grep` denial in a
  session that did localize. The test also asserts that the six deliberately
  excluded operations still exist, so a removal upstream is not mistaken for
  the exclusion. (#37)

### Fixed

- **A JSON answer whose first item exceeds the output ceiling is no longer
  returned as an empty list.** `wrap_json` trims an oversized payload by
  keeping the longest prefix of its item list that fits, and the search
  returns zero when the first item alone is over the ceiling. The document
  then carried `"files": []`, which no consumer can tell from a map that
  ranked nothing: the metadata beside it read `shown: 0`, and a reader takes
  that as a fact about the repository rather than about the ceiling. The
  first item is now returned whole and the payload is marked as knowingly
  over the ceiling, which is the trade the untrimmable branch already took --
  an honest oversized answer beats a silently mangled one. `truncated.reason`
  distinguishes the two, so a caller sizing its own context can still tell
  which it received.

  The defect predates this release and is not caused by the row grammar:
  0.6.7 reproduces it at `--budget 12000`. What changed is how often it
  fires. Denser rows fit more symbols into the same text budget -- 421
  against 280 on one measured map -- and the JSON form of those extra
  symbols crosses the 16000-token ceiling at the default auto budget, where
  the sparser rows stayed under it. Measured on the 60-instance deterministic
  arm of swe-explore-bench: three instances returned a collapsed map and one
  returned no regions at all, including one whose gold file the map had
  ranked first.

### Not changed

- **The gate still unlocks once per session.** Filed as item 3 of #38 and
  labelled there as a design observation rather than a bug. Both directions
  it suggests -- expiring the marker, re-locking on a repository change --
  add complexity, and the issue asks for a paired run showing the need before
  either ships. No such measurement exists yet.

## 0.6.7 -- 2026-08-25

Codex CLI runs the same gate.

### Fixed

- **Codex's unified-exec wrapper is gated.** Codex reports the canonical name
  `Bash` for ordinary shell calls, which 0.6.6 already covers, but names its
  unified-exec tool `exec_command`. That name fell through the hook as "not a
  search tool", so a client with unified exec enabled routed every search past
  the gate. `SHELL_TOOLS` now holds both names.

### Added

- **Codex CLI install instructions.** The two hook scripts are unchanged
  between clients: Codex uses the same `PreToolUse`/`PostToolUse` events, the
  same `session_id` / `tool_name` / `tool_input` payload fields, and the same
  exit-2-blocks-with-stderr contract. Three things differ and all three are
  configuration: the MCP server entry must be named `agentless` because the
  server name is the tool-name prefix the mark hook matches, the recommended
  matcher gains `exec_command`, and Codex requires the hooks to be reviewed
  once with `/hooks` before it will run them.

### Known gaps

- **Codex defers MCP tool schemas and offers no eager-loading control.** The
  `anthropic/alwaysLoad` hint the server sets is Anthropic-specific and absent
  from Codex; its own `tool_search_always_defer_mcp_tools` is fixed on. Codex
  therefore runs the deferred-plus-gate configuration, which 0.6.2 measured as
  indistinguishable from eager on every metric, rather than the eager one
  0.6.3 chose.
- **`exec_command` gating is untested against a live unified-exec session.**
  The name comes from Codex's hook documentation and is covered by a unit
  test; no run with that feature enabled has exercised it.

## 0.6.6 -- 2026-08-25

The gate covers search routed through the shell. Closes #33.

### Fixed

- **A `Bash` command that searches the tree is gated like a `Grep`.** The
  PreToolUse matcher keyed on the tool names `Grep|Glob`, but a harness that
  instructs the model to search with `grep`, `rg` or `find` as shell strings
  produces payloads whose tool name is always `Bash`. Those never reached the
  check hook, so in that mode the deny half of the gate was dormant and the
  ordering constraint failed open. This is the gate's own rule -- condition on
  the invariant, not a proxy -- applied to the gate itself: the invariant is
  "no broad text search before localization" and two tool names were the
  proxy. The recommended matcher is now `Grep|Glob|Bash`.
- **The heuristic denies only what parses cleanly as a tree search.** `rg`
  with no path operand or a directory operand, `grep` with a recursive flag
  (including a bundled cluster such as `-rn`), and `find` with
  `-name`/`-path`/`-regex`. Everything else passes: a pipe filter over another
  command's output, `grep` reading stdin, a search scoped to one existing
  file, a command that cannot be parsed, and any command that is not a search. Most
  `grep` in a shell session filters console output and touches no repository
  file, so that is the false-positive budget the rule is built around.
- **One marker still governs both routes.** A structural call unlocks the
  shell path and the native path together, and after unlock no command is
  parsed at all.

### Known gaps

- **This half of the gate is a weaker guard and fails open by design.** Shell
  text cannot be parsed in general. `git grep`, a search assembled through
  `xargs` or a subshell, and any command whose name arrives through a variable
  all pass unexamined. Denying on doubt would spend the gate's credibility on
  calls that touch no repository file, so doubt reads as allow.
- **The shell heuristic is unmeasured.** The paired benchmark behind the
  "recommended install" claim covered the tool-name matchers. This rule has a
  different error profile, and a Bash-first arm should be measured before the
  claim is extended to it.

## 0.6.5 -- 2026-08-25

The gate's two halves now agree on what counts as already localized, and every
decision logs the operation it acted on.

### Fixed

- **`read(slice)` unlocks broad search.** The check hook already lets an
  exact-file `Grep` through before any unlock, on the grounds that the caller
  has localized that search itself. `read(slice)` names a file *and* a line
  range, which is stronger evidence of the same thing, yet 0.6.4 refused it as
  a "raw read". The two halves of one gate disagreed about the same rule. The
  v1 spelling `read_slice` unlocks with it. `read(dir)` stays out on the
  distinction that does hold: a directory listing is how you look for a file,
  not evidence that you found one.
- **The gate log records the `operation`, not only the tool.** Now that
  `read(slice)` and `read(dir)` are treated differently, a log naming only
  `read` could not say afterwards which one a session was refused. A benchmark
  run against 0.6.4 hit exactly that: 32 refused `read` calls that could not be
  split. Both `structural_call` and `agentless_call_ignored` records carry the
  field.

### Measured

- **The 0.6.4 gate narrowing has no detectable effect on retrieval, and the
  method that would have reported one is unreliable at this sample size.** A
  paired 60-instance run on SWE-Explore-Bench, both arms on the same build,
  differing only in the unlock rule, returned three significant losses out of
  seventeen metrics. Splitting the instances by whether the gate ever fired
  dissolves them: the gate fired in 12 of 60, and `hit_file_rate`'s loss is
  *larger* in the 48 instances it never touched (-0.068) than overall (-0.054).
  In those 48 the two arms were the same configuration, so that figure is the
  benchmark's noise floor rather than an effect. Counting which arm each metric
  favours makes the point plainly: 16 of 17 favour the old gate overall, and 13
  of 17 still favour it in the subset where nothing was ever denied.
- **Consequence for earlier releases.** The paired bootstrap resamples
  instances and treats each score as fixed, so it never modelled the agent's
  run-to-run variance. Effects at or below roughly 0.05 on these metrics are
  not resolvable at n=60 without a same-arm replicate, which includes the
  gate's own founding result against the grep baseline (+0.052
  `weighted_core_coverage`). Those results are not withdrawn; they are
  unreplicated, and future arms should quote a measured noise floor beside the
  effect.

### Kept

- **The gate still fires on the rule 0.6.4 introduced.** `capabilities`,
  `symbols(locate)` and the shape listings do not unlock broad search, and the
  marker is still a digest of the session id. Nothing in the measurement
  disconfirmed the narrowing; it closed a real hole and a real path-escape, and
  it is kept on those grounds rather than on a retrieval claim.

## 0.6.4 -- 2026-08-25

`validate` runs one command batch per distinct result rather than per
candidate, and the structural-first gate distinguishes localizing calls from
diagnostics.

### Changed

- **`validate` groups candidates by their exact resulting file state and runs
  each group once.** Every candidate is normalized against unpatched HEAD
  before any command is scheduled; candidates whose changed paths and contents
  are byte-identical share one worktree and one command batch, while each
  keeps its own id, index and vote multiplicity. Sampling the same fix twice
  used to cost two full suite runs. Grouping keys on the exact tree delta and
  never on the AST equivalence key: two candidates that are AST-equivalent but
  source-different still execute separately, because only byte-identical
  content proves the two worktrees are the same.
- **A candidate whose regression command fails no longer spends a reproduction
  command.** The vote's reproduction rung requires `regression_passed and
  reproduction_passed`, and the regression rung ignores reproduction
  entirely, so the second command cannot change that candidate's rank. Its
  `reproduction` is reported `not_evaluated` rather than guessed.
- **Verdict records carry `execution_group` and `executed_as`.** Both fields
  are additive: `load_verdicts` reads named fields, so an older reader is
  unaffected. `executed_as` names the representative whose command evidence a
  record reuses, and output tails ride with that representative rather than
  being copied onto every member.
- **A candidate that cannot be parsed or normalized costs no worktree.** The
  refusal now happens in the planning pass, not inside a worktree created for
  it.
- **The structural-first gate keys on localization, not on any Agentless
  call.** `orient(map|path)`, `symbols(find|overview|expand|explain)` and
  `find_referencing_symbols` unlock broad search. Diagnostics, raw reads,
  `symbols(locate)` and the shape listings
  `orient(communities|cycles|diagram|health)` do not, so `capabilities` can no
  longer unlock `Grep`. A `Grep` scoped to one existing file is allowed before
  unlock, because the caller has already localized that search.

### Fixed

- **An untrusted `session_id` no longer becomes a filesystem path component.**
  The gate marker is now `/tmp/agentless_gate/<sha256(session_id)>.json`
  carrying an unlock receipt, where it was `<session_id>.ok`. A session id
  containing path separators previously escaped the marker directory.
- **A verdict that did not apply no longer carries an equivalence key.** The
  planning pass computes a key before the run, and projecting it onto a
  representative's `failed` or `not_evaluated` record made the receipt state
  two incompatible things about one candidate. The vote excluded those
  candidates on `applied` and `measured` first, so no ranking was affected.
- **The check hook logs a tool it does not govern as `not_a_search_tool`.** It
  read as `malformed_payload`, which named a broken `Grep` rather than a hook
  matched more widely than the gate.
- **The gate fails open when `/tmp` cannot hold session state.** The check
  hook proves it can write a marker before it enforces one's absence;
  otherwise a read-only `/tmp` denied every search for the whole session.

### Kept

- **Both hooks still fail open.** Malformed stdin, a payload with no session
  id, or any internal error exits 0 and allows the call. The mark hook reads
  the call and not its result: `tool_response` has no shape it can read a
  success out of across every tool it matches, so an Agentless call that
  errored still unlocks.
- **`--jobs` still produces the same verdicts document at any value.** Output
  order is sorted by candidate index, not by completion.

## 0.6.3 -- 2026-08-25

One ranking fix and one reversal: the map answers with relatives of the seed
instead of the repository's hubs, and the five MCP tools ask for eager schema
loading again.

### Fixed

- **The ranking walk steps both ways, so a seeded map stops padding rank two
  onward with high-centrality noise.** Reference edges run referrer to
  definer, so a walk that only followed them left every seed heading downhill
  into whatever that file imports -- the utility modules every file imports
  and which therefore rank high under any personalization. `map --focus
  UnicodeUsernameValidator` on Django answered with the class's own file at
  rank one and `django/utils/translation/__init__.py`, 30-plus irrelevant
  symbols of it, at rank two. The walk now also steps referrer-wards at half
  weight (`BACKFLOW_WEIGHT`), which is what makes the files that *use* a seed
  reachable from it: before, a file referencing the seed scored exactly zero,
  the same as a file with no connection to it at all. The graph itself keeps
  its direction -- `flood` and `reverse_adjacency` are unchanged; only the
  ranking walk reads it as undirected.
- **A resolved seed leads the ranked list.** It is the file the caller named,
  and the walk is the map's guess about what else is relevant, so direct
  evidence opens the answer. This was already wrong before the change above:
  on 5 of 24 seeded Loc-Bench instances the walk gave rank one to some other
  file, which reads as the map ignoring the focus.
- **Test files are held out of the ranking rather than merely absent from
  it.** The test companion section exists because a test was a pure source of
  rank, which backflow would have undone -- a suite references many files, and
  a leaf they reference has nowhere else to send its rank, so tests would have
  ranked above their subjects. `personalized_pagerank` now takes the pure
  sources explicitly and the map passes its test paths. Measured: without the
  rule, test files took 30 of 250 top-5 slots on the Loc-Bench subset, against
  9 before the change; with it, 7.
- **Measured on 50 Loc-Bench V1 instances, deterministic and model-free.**
  Seeded: `acc_any@5` 0.540 to 0.660, `nDCG@10` 0.370 to 0.430, MAP 0.295 to
  0.374. Unseeded: `acc_any@5` 0.340 to 0.480, `nDCG@10` 0.194 to 0.253, MAP
  0.136 to 0.199. Paired over instances with a 10,000-sample bootstrap, MAP
  gains +0.079 (95% CI +0.029 to +0.132, 29 instances better and 10 worse) and
  `nDCG@10` +0.060 (95% CI +0.009 to +0.112). `recall@10` moves +0.006 (95% CI
  -0.071 to +0.084), so this buys precision at the top of the list and costs
  no coverage -- unlike the span-cropping arms tried earlier, which bought
  precision by losing it. Two consecutive runs differed on 0 of 50 instances.

### Changed

- **`anthropic/alwaysLoad` is restored on the five v2 tools.** 0.6.2 removed
  it on the reasoning that the structural-first gate's own denial loads each
  schema on demand, so eager loading charged every session a context cost for
  adoption the gate already guaranteed. The premise was not measured, and it
  is wrong. Reading the harness token accounting for the two arms -- same 60
  tasks, same gate, same prompt, differing only in schema policy -- deferral
  cost *more* on every measure: cache-creation tokens +2,563, cache-read
  tokens +19,014, turns +0.67, output tokens +303, wall +4.9s, all paired
  per-instance. No interval excludes zero, so the honest claim is that
  deferral bought no measurable saving, not that it was significantly worse.
  The mechanism explains the direction: deferring does not keep the schemas
  out of context, it makes the agent spend a round trip fetching them first.
- **The quality metrics were indistinguishable, and the one exception does not
  track schema policy.** Across the same paired comparison, every metric sat
  inside its interval except `recall@100`, where deferral led by 0.017 -- one
  significant result among roughly 22 tests at n=60. It reads as noise rather
  than an effect, and the arm ranking says the same thing: the tools-only arm
  is eager-loaded and holds the highest `recall@100` of any arm (0.1351),
  which a context-pressure story cannot produce.
- **What eager loading buys is state at the moment the gate fires.** Loading a
  schema because a call was blocked makes the tool callable; holding it from
  the first turn makes the tool considered, by an agent that knows what it
  answers before it picks a first move. That is a reasoning argument, not a
  measured one, and it is the tie-breaker rather than the case: the case is
  that deferral cost a round trip and returned nothing.
- **The shipped prose matches the server again.** The README section is now
  "Eager tool schemas" and states the cost as well as the reason; the packaged
  agent guide and the skill say the tools ask to be loaded eagerly. The gate
  remains the load-bearing mechanism in both policies, and the sections that
  describe it are unchanged.

## 0.6.2 -- 2026-08-24

A packaging-level change to how the MCP tools reach an agent. Nothing inside
the tools behaves differently.

### Changed

- **The five MCP tools no longer request eager schema loading.** 0.5.0
  published `anthropic/alwaysLoad` on `orient`, `symbols`,
  `find_referencing_symbols`, `read` and `capabilities`, so that a client which
  defers tool schemas behind a search step -- Claude Code tool search -- held
  all five in context from the first turn. The tools now publish no such hint,
  and a deferring client loads each schema when a session first needs it. The
  reason is the structural-first gate in `contrib/hooks/`: it denies `Grep` and
  `Glob` until the session has made one `mcp__agentless__` call, so an agent's
  first native search is redirected to these tools and the client loads the
  deferred schema at that moment. Eager loading paid a per-session context cost
  for the adoption the gate now guarantees.
- **This reverses the 0.5.0 `alwaysLoad` decision deliberately, on
  measurement.** In a paired comparison on SWE-Explore-Bench against a healthy
  server -- n=60 issue-localization tasks on Sonnet -- an arm restricted to the
  agentless tools beat a free-choice arm head to head on precision (+0.062),
  recall (+0.041) and F1 (+0.040), with every 95% confidence interval excluding
  0. What moved those numbers was the ordering, which the gate enforces, not
  the schema budget the hint spent.
- **The shipped configuration was measured as its own arm before release.**
  The gate against this release's deferred schemas, on the same 60 tasks,
  matches the eager-schema gated arm within every confidence interval except
  `recall@100`, which moves +0.017 in the deferred arm's favour -- one
  significant result among roughly 22 tests, so read it as no cost and
  possibly a small benefit. Full numbers and the arm definitions are in
  `docs/analysis/benchmark-methodology.md`.
- **Without the gate installed, the deferred schemas make native search the
  path of least resistance again.** A deferred tool is not a callable tool, and
  `Grep` loads from the first turn. Install the gate. The README section
  "Structural-first gate" is the recommended setup, and this release assumes an
  ordering mechanism of that kind exists client-side.

### Fixed

- **The test suite scrubs ambient `GIT_*` variables before any test runs.**
  Git exports `GIT_DIR` to hook processes, and `GIT_DIR` overrides the `-C` a
  fixture git call is given: a suite run from inside a pre-push hook
  reinitialized the enclosing repository as bare and rewrote its index with
  fixture files. The package's own git calls already scrubbed the family
  (`core.gitinfo.subprocess_env`); `tests/conftest.py` now applies the same
  scrub once at import.

### Kept

- **The five-tool surface, including `capabilities`.** It is the diagnostic for
  the degraded path: agents never reached for it against a healthy server (0 of
  60 tasks) and called it in 46 of 60 tasks against a server that answered
  about empty repositories, which makes its usage rate a distress signal worth
  publishing. Deferred, it costs a session nothing until something goes wrong.

## 0.6.1 -- 2026-08-24

A correctness release with one fix, and a correction to what 0.6.0 claimed.

### Fixed

- **A root an enclosing repository ignores is no longer served as empty.**
  `walk_repo` took the git branch whenever git answered for the root, which is
  a correlate rather than the invariant. When the served root sits inside an
  enclosing work tree that ignores it wholesale -- a snapshot unpacked under a
  gitignored `repos/` directory, carrying no `.git` of its own -- git answers,
  `git ls-files --cached --others --exclude-standard` returns zero paths, and
  every tree view, directory listing and map built on the walk reported an
  empty repository for a tree full of files. The branch now keys on ownership:
  git's listing is used when the answering repository's top level is the root
  itself, or when `git check-ignore` says that repository does not exclude the
  root. A disowned root takes the bounded walk, exactly like a root outside any
  repository. When `check-ignore` cannot answer -- a timeout, a git that cannot
  be run, git's fatal exit 128 -- the git listing is kept, so the fix cannot
  widen into a fallback for roots that list correctly today.
- **`core.treewalk.is_git_repo` is gone,** replaced by the private
  `_git_listing_speaks_for`. It had one caller, the one above, and a predicate
  that answers "does git answer for this path" is the defect waiting to be
  reintroduced by the next caller that reaches for it.

### Correction to the 0.6.0 entry

The 0.6.0 entry below is kept as published. Its benchmark validation is not.

- **0.6.0's benchmark validation was invalid, and the defect above is why.**
  The SWE-Explore-Bench harness unpacks each instance's snapshot repository
  into a gitignored directory inside the bench work tree, so every repository
  under test was a disowned root. The server listed zero files for all of them,
  in the 0.5.0 run and in the 0.6.0 run alike. Both runs therefore measured the
  server answering about empty repositories, not about the code they contained.
- **The "recovers test-file localization" claim is unvalidated,** pending a
  re-run of the benchmark against 0.6.1. Nothing in 0.6.0 is withdrawn on the
  strength of those numbers either; they say nothing in either direction.
- **The mechanical `is_test_path` widening stands.** It was measured against
  the ground-truth file lists rather than through the server: 11 more
  ground-truth files are recognised as tests, and none that were recognised
  before are lost. That measurement does not touch the walk.

## 0.6.0 -- 2026-08-24

Recovers test-file localization and adds a structural-health view. The
benchmark regression this release exists for was algorithmic, not a tuning
mistake: `build_graph` writes edges referrer to definer, so a test file is a
pure source with no inbound weight, and a ranking that scores inbound weight
could never place one however directly it exercised the code above it.

### New

- **`orient(map)` lists the tests that exercise the files it ranked.** A
  backward flood over the reference graph finds them and reports each as one
  row with a real `path:start-end` span, outside the token budget the ranked
  files are packed into. The section is omitted entirely when it is empty.
- **`orient(health)` and `agentless-mcp health`.** Orphan candidates, unused
  exports and hubs over the resolved graph, gated on same-file and imported
  evidence tiers with the discounted tiers named per row.
- **`core.graph.flood`.** A depth-bounded breadth-first walk, forward or
  backward, that reports how far each reachable file is and whether it
  finished looking.
- **`relation_weights` project-config key.** Weights edges by relationship
  kind. Off by default, and **not language-neutral**: only the Python class
  handler fills in the base classes it reads.
- **Community identity.** Each community carries `member_hash`, equal exactly
  when the member set is equal, so a group can be matched across two runs.
- **`SyntaxVerdict.first_error_line`.** A failing verdict names the line of
  the new content's first parse error instead of only a count.

### Behaviour changes

Read this section before upgrading a script or an agent loop.

- **`is_test_path` replaces `_defined_in_tests` and is public.** It now
  recognises in-package test names -- `config/os_test.go`,
  `shareUrl.test.ts` -- which the directory rule alone could not see. Note
  that a repository keeping OpenAPI or protocol documents under `spec/` has
  those files read as tests, which excludes them from `health` and ranks them
  below production among shared-caller candidates.
- **Reference sites truncate round-robin rather than by a flat prefix cut.**
  The old cut was alphabetical, so `src` sorted before `tests` and the dropped
  tail was disproportionately test files.
- **The map's JSON gains a `test_companions` key** carrying `total`, `limit`,
  `omitted`, `exhausted` and `rows`. Additive: no existing key changed.
- **The rendered companion row reads `-- file references`, not `covers`.**
  The span is one referencing symbol while the named files are the whole
  file's reach, and the old wording read as a promise that the cited lines
  mentioned every name beside them.
- **A capped companion walk says so.** `test_companions.exhausted` is true
  when the backward walk hit its node bound, and the rendered section adds a
  note. Without it a truncated reach set read as a complete one, which
  reports a test as absent that nobody looked for.

### Fixed

- **The companion walk no longer rebuilds its candidate set per test file.**
  The set depends only on the flood depth, so it is built once per depth.
  Measured on a synthetic graph of 8000 test files and 8000 helpers: 4.23s
  before, 0.019s after, and the cost is now linear rather than quadratic.
- **`community_hash` deduplicates its members** before hashing, so the digest
  is a function of the member set the docstring promises. No shipped caller
  passes duplicates, so no digest changes.
- **`base_name` moved to `core.symbols`,** the only home below both `graph`
  and `resolve` that does not close an import cycle.

## 0.5.1 -- 2026-08-23

A correctness and security release. No new features.

Every fix below was reproduced with a command before it was written and
re-verified by an independent reviewer afterwards. Where a fix changes what an
existing invocation does, it is listed under **Behaviour changes** rather than
folded into the fix list, because a patch version number is not a place to hide
one.

### Behaviour changes

Read this section before upgrading a script or an agent loop.

- **`expand` reports a partial batch as a failure.** It now exits 1 when any
  requested id fails to resolve; it previously exited 1 only when *none*
  resolved. A batch that answered 49 of 50 ids exited 0 before and exits 1 now.
  This matches `skeleton`, and it exists because a partial answer returned as
  success is the failure this release is largely about.
- **`expand` writes its failures to stderr.** They used to be rendered into
  stdout among the symbol bodies, so a caller parsing stdout received the
  failure report as if it were content.
- **Numeric ceilings are enforced on the command line.** `--limit` above 500,
  `--depth` above 20, `--max-entries` above 20000, `--context` above 200,
  `--max-nodes` above 500 and `--resolution` above 100 previously succeeded on
  the CLI while the MCP door refused them. Both doors now apply the same rule,
  which lives once in `util/bounds.py`. The numbers are the ones the MCP schema
  already published, so no previously-documented limit changed.
- **`map --budget` is bounded.** Values below 200 or above 64000 are refused.
  The configuration file and the MCP schema already enforced that range; the
  CLI flag did not.
- **`diagram --max-edges 0` is accepted over MCP.** The schema required at
  least 1. Zero reference edges is a legible diagram, and the CLI always
  allowed it.
- **`application.symbol_service.render_expansion` no longer returns the
  unresolved rows.** They moved to `unresolved_lines`, which callers rendering
  the text form themselves should now also call. Both shipped adapters were
  updated.

### Security

Every item here is reachable from a repository someone else wrote.

- **A filename can no longer forge the tool's own framing.** The receipt's
  summary line was interpolated unescaped, so a path containing a newline
  produced a second `#`-prefixed line inside the region an agent is told to
  trust -- above the untrusted-content banner, where it can carry directive
  prose. Reached through `diagram --focus`.
- **A filename can no longer forge a structural row.** Four renderer sinks
  emitted a service-built message unescaped, so a path embedded in a stable id
  could end the line early and have the remainder read as tool output. Reached
  through `path` and `diagram`.
- **Scratch worktrees stay out of the repository under analysis.** The
  containment guard compared an unresolved cache path against a resolved
  repository root, so pointing `XDG_CACHE_HOME` at a symlink into the
  repository walked through it and created worktrees inside the tree being
  analysed.
- **A manifest symlinked out of the repository is refused, and says so.**
  `lint` read `pyproject.toml` and `requirements*.txt` without a containment
  check, so a hostile repository could have its declared dependencies read from
  any file the user could read. The refusal is reported as a warning rather
  than a silent empty result, so an empty declared set is not mistaken for
  "this project declares nothing".
- **Escaped output is encodable.** A filename that is not valid UTF-8 reached
  the renderer as a lone surrogate and raised at encode time. `U+2028` was also
  escaped as `\x2028`, which reads back as a space followed by `28`.
- **The validation guard sees around path spellings.** `./` and `../` forms of
  a protected test-configuration path walked past the prefix test that the
  canonical spelling was caught by.

### Correctness

- **A patch naming a non-ASCII path no longer edits the wrong file.** The path
  header test was ASCII-only, so `src/naïve.py`, `src/café/app.py` and any
  other non-ASCII path was read as prose and its block silently inherited the
  previous block's path -- an edit applied to a file nobody named, reported as
  clean.
- **A truncated diff section is refused rather than noted.** A section carrying
  hunks but no `---`/`+++` pair reported "mode change only, so there is no
  content to check". A hunk whose body outran its declared counts and whose
  first excess line was blank or `--` ended the hunk there and silently skipped
  every later hunk in that file.
- **The patch linter stops going blind after a nested format spec.** A doubled
  brace was treated as an escape at every depth, so `f"{n:>{w}}"` left the
  scanner inside a string for the rest of the fragment and every later check
  returned no finding rather than reporting a gap.
- **The patch linter no longer misreads `lambda`.** An unbracketed lambda
  parameter list was split on its own commas, producing wrong argument counts
  in both directions. It now declines to judge, as it already did for star-args.
- **An unreadable cache is reported, not treated as an absent one.** A disk I/O
  error reading the indexed file list was answered as "no usable index", which
  silently re-parsed the repository and reported the cache as fresh.
- **A schema migration is one transaction.** The version bump dropped and
  recreated tables as independent statements, so an interrupted upgrade could
  leave a database that no later run would repair.
- **`index` refuses instead of crashing.** A full disk or an unwritable cache
  directory ended the command in a raw traceback.
- **A distinct module no longer shares a diagram label.** Two paths differing
  only outside the mermaid label allowlist rendered as the same box.
- **Suppressed configuration warnings are counted honestly.** One oversized
  warning suppressed every smaller warning behind it, and the count line
  implied the shown warnings were the first ones.

### Performance

- **The Python reference pass is linear again.** A scope lookup walked a node's
  parent chain per identifier, so cost was proportional to identifiers times
  parse depth -- and a left-nested expression makes depth equal file size. A
  6 KB file holding one long chained expression took **7.64 s**; the same file
  takes **0.007 s**. A realistic 8.5 KB type union of 1200 members took
  **3.94 s** and takes **0.005 s**. With the 1 MB per-file cap, a single
  generated file could stall every scan of a repository. The resolved edge set
  is byte-identical across the change on a pinned 178-file, 20-language corpus.

### Extraction

- **C and C++ member definitions are symbols.** An out-of-line definition, a
  constructor, a destructor, an `operator==` and an in-class method were all
  absent: a routine `.cpp` yielded one symbol out of five function definitions.
- **Java, Kotlin, Scala, PHP and C# imports bind the name they import.** Those
  five recorded no bound name, so a call through an imported symbol resolved as
  a repository-wide name guess rather than as an import.
- **A visibility keyword beats the underscore convention.** A `private` method
  in TypeScript, TSX, JavaScript or Swift was reported public.
- **Package imports resolve in a `src/` layout.** A package named through its
  `__init__.py` matched no file, so any import cycle routed through one was
  invisible. Unresolved internal imports on this repository fell from 115 to 18.
- **Rationale comments keep their line numbers.** A form feed, vertical tab,
  `U+0085` or `U+2028` inside a block comment shifted every marker after it,
  because the split disagreed with the row grammar the parser used.
- **The built-in name set no longer moves with the interpreter.** It was read
  from the running `builtins`, so the same repository at the same commit
  classified names differently under 3.10 and 3.13 while the cache key stayed
  the same.

### Continuous integration

- **A failing test suite fails the build again.** The test step piped pytest
  through `tee` under a shell without `pipefail`, so the step reported success
  whatever pytest returned.
- **The skip ceiling counts skipped tests.** It counted summary lines, which
  pytest groups, so it measured distinct skip reasons instead.

### Upgrading

The cache schema is version 12. A database written by any earlier release,
including 0.5.0, is discarded and rebuilt on first use; no action is required
and no answer is served from stale rows. The rebuild is the only cost.

Every released build wrote schema 7, so the rebuild would have happened at any
version number above it. Version 12 rather than 11 exists for a narrower case:
the staleness check compares versions for inequality, so anyone who ran an
unreleased build of this work already holds a version 11 cache, and 11 would
not have invalidated it -- it would have gone on answering from rows the
pre-fix extractor wrote. If you tested this branch before release, this bump is
what clears that for you.
