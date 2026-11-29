use super::Named::{Folder, Moved, Source};
use super::{named_paths, writes};

#[test]
fn each_write_form_is_a_write() {
    let forms = [
        "cat > src/a.py <<EOF",
        "echo x >> notes.txt",
        "echo x|tee out.rs",
        "sed -i 's/a/b/' src/a.py",
        "sed -n 1p x | sed --in-place s/a/b/ y",
        "perl -pi -e 's/a/b/' a.js",
        "python -c \"Path('a.py').write_text('x')\"",
        "python -c \"f = open('a.py', 'w')\"",
        "patch -p1 < fix.diff",
        "git apply fix.diff",
        "cp a.py b.py",
        "mv a.py b.py",
        "prettier --write src",
        "ruff format --in-place src",
        "dd if=a of=b",
    ];
    for command in forms {
        assert!(writes(command), "{command}");
    }
}

#[test]
fn reads_and_descriptor_redirects_are_no_write() {
    let forms = [
        "ls -la",
        "git status",
        "cat src/a.py",
        "cargo build 2>&1",
        "cargo test > /dev/null",
        "make >/dev/null 2>&1",
        "uv run script.py",
        "grep -n x src/a.py | head",
    ];
    for command in forms {
        assert!(!writes(command), "{command}");
    }
}

#[test]
fn a_redirect_with_a_target_after_blanks_is_a_write() {
    assert!(writes("echo x >   out.txt"));
    assert!(writes("echo x >out.txt"));
    assert!(!writes("echo x > "));
    assert!(!writes("echo x >"));
}

#[test]
fn only_tier_one_source_paths_are_named() {
    let command = "sed -i s/a/b/ src/a.py docs/x.md lib/b.rs ./c.ts notes.txt build/d.pyc";
    assert_eq!(
        named_paths(command),
        [Source("src/a.py"), Source("lib/b.rs"), Source("./c.ts")]
    );
    assert!(named_paths("ls -la").is_empty());
}

// A `>` inside quotes is part of an argument, not a redirect.
#[test]
fn a_quoted_greater_than_sign_is_no_write() {
    let forms = [
        "rg 'fn x() -> Y' src",
        "grep -n \"=>\" src/a.ts",
        "awk '$1 > 5' data.txt",
        "git log --format='%h -> %s'",
    ];
    for command in forms {
        assert!(!writes(command), "{command}");
    }
}

#[test]
fn a_redirect_outside_quotes_is_a_write_on_any_line_and_after_an_open_quote() {
    let forms = [
        "rg 'a > b' src > out.txt",
        "cat > c.py <<'EOF'\nx = 1\nEOF",
        "echo hi\necho x >> log.txt",
        "echo it's > a.txt",
        "cmd &> all.log",
        "(echo x>out.txt)",
    ];
    for command in forms {
        assert!(writes(command), "{command}");
    }
    assert!(!writes("cmd >> /dev/null 2>&1"));
    assert!(!writes("cmd > \"/dev/null\""));
}

#[test]
fn the_folders_of_cd_pushd_and_git_c_are_named_in_command_order() {
    let command = "cd /r/one && cat > c.py; pushd 'my repo' && git -C ../two add x.rs";
    assert_eq!(
        named_paths(command),
        [
            Moved("/r/one"),
            Source("c.py"),
            Moved("my repo"),
            Folder("../two"),
            Source("x.rs"),
        ]
    );
}

#[test]
fn a_folder_that_the_shell_expands_or_an_option_is_not_named() {
    let command = "cd \"$REPO\" && cd - && cd `pwd` && cd -P /x && cd && git -C src/*";
    assert_eq!(named_paths(command), Vec::new());
}
