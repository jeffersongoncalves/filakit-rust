//! Runs the built `filakit` with fake `laravel`, `git` and `composer` programs
//! first on PATH; each fake logs its arguments and fails when `FAKE_FAIL` names it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Run {
    code: i32,
    out: String,
    log: String,
}

fn fakes(dir: &Path) {
    for name in ["laravel", "git", "composer"] {
        if cfg!(windows) {
            let script = format!(
                "@echo off\r\n>>\"%FAKE_LOG%\" echo {name} %*\r\nif \"%FAKE_FAIL%\"==\"{name}\" exit /b 1\r\nexit /b 0\r\n"
            );
            std::fs::write(dir.join(format!("{name}.cmd")), script).unwrap();
        } else {
            let path = dir.join(name);
            let script = format!(
                "#!/bin/sh\necho \"{name} $*\" >> \"$FAKE_LOG\"\n[ \"$FAKE_FAIL\" = {name} ] && exit 1\nexit 0\n"
            );
            std::fs::write(&path, script).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
    }
}

fn filakit(test: &str, args: &[&str], stdin: &str, fail: &str) -> Run {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("filakit-test-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    fakes(&dir);
    let log = dir.join("calls.log");
    let path = std::env::join_paths(
        std::iter::once(dir.clone())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_filakit"))
        .args(args)
        .env("PATH", path)
        .env("FAKE_LOG", &log)
        .env("FAKE_FAIL", fail)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let run = Run {
        code: output.status.code().unwrap(),
        out: String::from_utf8_lossy(&output.stdout).to_string()
            + &String::from_utf8_lossy(&output.stderr),
        // Windows quotes `.cmd` arguments holding `=`; the callee strips them.
        log: std::fs::read_to_string(&log)
            .unwrap_or_default()
            .replace('"', ""),
    };
    let _ = std::fs::remove_dir_all(&dir);
    run
}

#[test]
fn lists_all_starter_kits_grouped_by_version() {
    let r = filakit("kits", &["kits"], "", "");
    assert_eq!(r.code, 0, "{}", r.out);
    for s in [
        "INFO  Filament v5.",
        "filakitphp/basev5",
        "Filament v4.",
        "filakitphp/basev4",
        "Filament v3.",
        "jeffersongoncalves/filakit\n",
    ] {
        assert!(r.out.contains(s), "missing {s:?} in {}", r.out);
    }
}

#[test]
fn filters_starter_kits_by_version() {
    let r = filakit("kits-v5", &["kits", "--filament=v5"], "", "");
    assert_eq!(r.code, 0);
    assert!(r.out.contains("jeffersongoncalves/filakitv5"));
    assert!(!r.out.contains("filakitphp/basev4"));
}

#[test]
fn shows_error_for_version_with_no_kits() {
    let r = filakit("kits-v2", &["kits", "--filament", "v2"], "", "");
    assert_eq!(r.code, 1);
    assert!(r.out.contains("No starter kits available for v2."));
}

#[test]
fn creates_app_with_kit_and_forwards_flags() {
    let r = filakit(
        "new-kit",
        &[
            "new",
            "test-app",
            "--kit=jeffersongoncalves/filakitv5",
            "--git",
            "--pest",
            "-f",
            "--github",
            "--database=pgsql",
        ],
        "",
        "",
    );
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(
        r.out
            .contains("Creating test-app with jeffersongoncalves/filakitv5...")
    );
    assert!(r.out.contains("Application test-app created successfully!"));
    assert_eq!(
        r.log.trim(),
        "laravel new test-app --using=jeffersongoncalves/filakitv5 -n --git --pest --force --github --database=pgsql"
    );
}

#[test]
fn fails_when_installer_fails() {
    let r = filakit(
        "new-fail",
        &["new", "test-app", "--kit=jeffersongoncalves/filakitv5"],
        "",
        "laravel",
    );
    assert_eq!(r.code, 1);
    assert!(r.out.contains("Failed to create the application."));
}

#[test]
fn prompts_for_name_version_and_kit() {
    let r = filakit("new-prompt", &["new"], "my-app\nv5\n1\n", "");
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(r.out.contains("What is the name of your application?"));
    assert!(r.out.contains("[v4] Filament v4"));
    assert_eq!(
        r.log.trim(),
        "laravel new my-app --using=filakitphp/basev5 -n"
    );
}

#[test]
fn filament_option_skips_version_selection() {
    let r = filakit(
        "new-v4",
        &["new", "test-app", "--filament=v4"],
        "Fila Kit v4\n",
        "",
    );
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(!r.out.contains("Which Filament version"));
    assert_eq!(
        r.log.trim(),
        "laravel new test-app --using=jeffersongoncalves/filakitv4 -n"
    );
}

#[test]
fn registers_a_private_repository() {
    let r = filakit(
        "repo-ok",
        &["add-repo", "git@github.com:vendor/my-skeleton.git"],
        "",
        "",
    );
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(
        r.out
            .contains("filakit new my-app --kit=vendor/my-skeleton")
    );
    assert!(
        r.log
            .contains("git ls-remote --heads git@github.com:vendor/my-skeleton.git")
    );
    assert!(
        r.log
            .contains("composer config --global repositories.vendor--my-skeleton git git@github.com:vendor/my-skeleton.git")
    );
}

#[test]
fn prompts_for_the_repository_url() {
    let r = filakit(
        "repo-prompt",
        &["add-repo"],
        "ssh://git@gitlab.com/vendor/my-skeleton\n",
        "",
    );
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(r.log.contains("repositories.vendor--my-skeleton"));
}

#[test]
fn rejects_a_non_ssh_url() {
    let r = filakit(
        "repo-bad",
        &["add-repo", "https://github.com/vendor/my-skeleton.git"],
        "",
        "",
    );
    assert_eq!(r.code, 1);
    assert!(r.out.contains("Invalid SSH URL"));
    assert!(r.log.is_empty());
}

#[test]
fn shows_ssh_setup_instructions_when_access_fails() {
    let r = filakit(
        "repo-noaccess",
        &["add-repo", "ssh://deploy@example.com:2222/vendor/kit.git"],
        "",
        "git",
    );
    assert_eq!(r.code, 1);
    assert!(r.out.contains("ssh -T deploy@example.com"));
    assert!(!r.log.contains("composer"));
}

#[test]
fn fails_when_composer_config_fails() {
    let r = filakit(
        "repo-composer",
        &["add-repo", "git@github.com:vendor/my-skeleton.git"],
        "",
        "composer",
    );
    assert_eq!(r.code, 1);
    assert!(r.out.contains("Failed to register"));
}

#[test]
fn help_lists_every_command() {
    let r = filakit("help", &["--help"], "", "");
    assert_eq!(r.code, 0);
    for cmd in ["new", "kits", "add-repo", "self-update"] {
        assert!(r.out.contains(cmd), "{}", r.out);
    }
}
