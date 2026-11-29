use super::own_keys;
use crate::Git;
use crate::testing::Scratch;

#[test]
fn the_local_filter_textconv_and_diff_command_keys_are_listed_and_other_keys_are_not() {
    let scratch = Scratch::new();
    let root = scratch.repo("repo", &[("a.py", "x = 1\n")]);
    scratch.run_git(&root, &["config", "filter.lfs.clean", "true"]);
    scratch.run_git(&root, &["config", "diff.py.textconv", "cat"]);
    scratch.run_git(&root, &["config", "diff.py.command", "cat"]);
    scratch.run_git(&root, &["config", "diff.py.xfuncname", "^def"]);
    scratch.run_git(&root, &["config", "core.editor", "vi"]);

    let keys = scratch.git().local_program_keys(&root);

    assert_eq!(
        keys,
        Ok(vec![
            "filter.lfs.clean".to_owned(),
            "diff.py.textconv".to_owned(),
            "diff.py.command".to_owned()
        ])
    );
}

#[test]
fn a_key_from_a_file_that_the_local_config_includes_is_listed() {
    let scratch = Scratch::new();
    let root = scratch.repo("repo", &[("a.py", "x = 1\n")]);
    let included = scratch.write("included.cfg", "[filter \"x\"]\n\tsmudge = cat\n");
    let path = included.to_str().expect("a UTF-8 scratch path");
    scratch.run_git(&root, &["config", "include.path", path]);

    let keys = scratch.git().local_program_keys(&root);

    assert_eq!(keys, Ok(vec!["filter.x.smudge".to_owned()]));
}

#[test]
fn a_global_filter_is_not_the_repository_own_and_no_key_gives_an_empty_list() {
    let scratch = Scratch::new();
    let root = scratch.repo("repo", &[("a.py", "x = 1\n")]);
    let global = scratch.write("global.cfg", "[filter \"lfs\"]\n\tclean = true\n");
    let git = Git::new(scratch.env_with(&[("GIT_CONFIG_GLOBAL", global.as_os_str())]));

    assert_eq!(git.local_program_keys(&root), Ok(Vec::new()));
}

// Only exit 1 means that no key matches: any other failure is an error, never an empty list.
#[test]
fn a_config_read_that_fails_gives_the_git_note() {
    let scratch = Scratch::new();
    let root = scratch.repo("repo", &[("a.py", "x = 1\n")]);
    let git = scratch.faked_git(
        "#!/bin/sh\necho 'fatal: bad config line 3' >&2\nexit 128\n",
        0o755,
    );

    let keys = git.local_program_keys(&root);

    assert_eq!(
        keys,
        Err("git config exited 128: fatal: bad config line 3".to_owned())
    );
}

#[test]
fn output_that_is_not_scope_and_key_pairs_does_not_parse() {
    assert_eq!(
        own_keys(b"local\0filter.a.clean\0global\0filter.b.clean\0worktree\0diff.x.textconv\0"),
        Ok(vec![
            "filter.a.clean".to_owned(),
            "diff.x.textconv".to_owned()
        ])
    );
    assert_eq!(own_keys(b""), Ok(Vec::new()));
    assert!(own_keys(b"local\0filter.a.clean").is_err());
    assert!(own_keys(b"local\0").is_err());
}
