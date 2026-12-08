mod kits;
mod out;
mod prompt;

use clap::{CommandFactory, Parser, Subcommand};
use kits::Kits;
use out::Out;
use regex::Regex;
use std::path::PathBuf;
use std::process::{Command as Process, ExitCode, Stdio};
use std::time::{Duration, Instant};

const REPO_OWNER: &str = "jeffersongoncalves";
const REPO_NAME: &str = "filakit-rust";

/// Scaffold Laravel applications with Filakit starter kits.
#[derive(Parser)]
#[command(name = "filakit", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new Laravel application using a Filakit starter kit
    New(NewArgs),
    /// List all available Filakit starter kits
    Kits {
        /// Filter by Filament version (v3, v4, v5)
        #[arg(long)]
        filament: Option<String>,
    },
    /// Register a private starter kit repository (via SSH) in the global Composer config
    AddRepo {
        /// The SSH URL of the private starter kit (e.g. git@github.com:vendor/my-skeleton.git)
        url: Option<String>,
    },
    /// Update the Filakit CLI to the latest version
    SelfUpdate {
        /// Only check for updates without installing
        #[arg(long)]
        check: bool,
    },
}

#[derive(clap::Args)]
struct NewArgs {
    /// The name of the application
    name: Option<String>,
    /// The starter kit package to use
    #[arg(long)]
    kit: Option<String>,
    /// The Filament version (v3, v4, v5)
    #[arg(long)]
    filament: Option<String>,
    /// Initialize a Git repository
    #[arg(long)]
    git: bool,
    /// Create a GitHub repository (optionally: "private" or "public")
    #[arg(long, num_args = 0..=1, default_value = "none", default_missing_value = "")]
    github: String,
    /// The default branch for the repository
    #[arg(long)]
    branch: Option<String>,
    /// The GitHub organization to create the repository for
    #[arg(long)]
    organization: Option<String>,
    /// The database driver (mysql, sqlite, pgsql, mariadb)
    #[arg(long)]
    database: Option<String>,
    /// Install Pest testing framework
    #[arg(long)]
    pest: bool,
    /// Use npm as the package manager
    #[arg(long)]
    npm: bool,
    /// Use pnpm as the package manager
    #[arg(long)]
    pnpm: bool,
    /// Use Bun as the package manager
    #[arg(long)]
    bun: bool,
    /// Use Yarn as the package manager
    #[arg(long)]
    yarn: bool,
    /// Install Laravel Boost
    #[arg(long)]
    boost: bool,
    /// Force install even if the directory already exists
    #[arg(short, long)]
    force: bool,
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            // Like Symfony Console: usage errors exit 1, help/version exit 0.
            return ExitCode::from(u8::from(e.use_stderr()));
        }
    };
    let out = Out::new();
    let ok = match cli.command {
        None => {
            let _ = Cli::command().print_help();
            true
        }
        Some(Command::New(args)) => new(&out, &Kits::embedded(), args),
        Some(Command::Kits { filament }) => kits(&out, &Kits::embedded(), filament.as_deref()),
        Some(Command::AddRepo { url }) => add_repo(&out, url),
        Some(Command::SelfUpdate { check }) => self_update(&out, check),
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn kits(out: &Out, kits: &Kits, filament: Option<&str>) -> bool {
    let versions = match filament {
        Some(v) if !v.is_empty() => {
            if kits.by_version(v).is_empty() {
                out.error(&format!("No starter kits available for {v}."));
                return false;
            }
            vec![v.to_string()]
        }
        _ => kits.versions(),
    };
    if versions.is_empty() {
        out.error("No starter kits available.");
        return false;
    }
    for version in versions {
        println!();
        out.info(&format!("Filament {version}"));
        for kit in kits.by_version(&version) {
            out.two_column(&kit.title, &kit.package);
        }
        println!();
    }
    true
}

fn new(out: &Out, kits: &Kits, args: NewArgs) -> bool {
    let Some(name) = args
        .name
        .clone()
        .or_else(|| prompt::text("What is the name of your application?"))
    else {
        out.error("The application name is required.");
        return false;
    };

    let package = match args.kit.clone().filter(|k| !k.is_empty()) {
        Some(kit) => kit,
        None => {
            let versions = kits.versions();
            if versions.is_empty() {
                out.error("No starter kits available.");
                return false;
            }
            let options: Vec<(String, String)> = versions
                .iter()
                .map(|v| (v.clone(), format!("Filament {v}")))
                .collect();
            let Some(version) = args
                .filament
                .clone()
                .or_else(|| prompt::select("Which Filament version do you want to use?", &options))
            else {
                return false;
            };

            let choices = kits.by_version(&version);
            if choices.is_empty() {
                out.error(&format!("No starter kits available for {version}."));
                return false;
            }
            let options: Vec<(String, String)> = choices
                .iter()
                .enumerate()
                .map(|(i, k)| ((i + 1).to_string(), k.title.clone()))
                .collect();
            let Some(index) = prompt::select("Which starter kit would you like to use?", &options)
            else {
                return false;
            };
            let index: usize = index.parse().unwrap_or(0);
            choices[index - 1].package.clone()
        }
    };

    println!();
    out.info(&format!(
        "Creating <comment>{name}</comment> with <comment>{package}</comment>..."
    ));
    println!();

    let mut command = Process::new(program("laravel"));
    command
        .args(["new", &name, &format!("--using={package}"), "-n"])
        .args(extra_args(&args));
    let success = match command.status() {
        Ok(status) => status.success(),
        Err(e) => {
            eprintln!("laravel: {e}");
            false
        }
    };

    println!();
    if !success {
        out.error("Failed to create the application.");
        return false;
    }
    out.info(&format!(
        "Application <comment>{name}</comment> created successfully!"
    ));
    true
}

/// The `laravel new` options forwarded as given.
fn extra_args(args: &NewArgs) -> Vec<String> {
    let mut extra: Vec<String> = [
        ("git", args.git),
        ("pest", args.pest),
        ("npm", args.npm),
        ("pnpm", args.pnpm),
        ("bun", args.bun),
        ("yarn", args.yarn),
        ("boost", args.boost),
        ("force", args.force),
    ]
    .iter()
    .filter(|(_, on)| *on)
    .map(|(flag, _)| format!("--{flag}"))
    .collect();

    match args.github.as_str() {
        "none" => {}
        "" => extra.push("--github".into()),
        visibility => extra.push(format!("--github={visibility}")),
    }

    for (opt, value) in [
        ("branch", &args.branch),
        ("organization", &args.organization),
        ("database", &args.database),
    ] {
        if let Some(value) = value {
            extra.push(format!("--{opt}={value}"));
        }
    }
    extra
}

/// `ssh://user@host[:port]/path` or scp-style `user@host:path` → (user, host, vendor/repo).
fn parse_ssh_url(url: &str) -> Option<(String, String, String)> {
    let re = Regex::new(
        r"^(?:ssh://([^@/]+)@([^:/]+)(?::\d+)?/|([^@/:]+)@([^:/]+):)(.+/[^/]+?)(?:\.git)?/?$",
    )
    .unwrap();
    let m = re.captures(url)?;
    let user = m.get(1).or(m.get(3))?.as_str().to_string();
    let host = m.get(2).or(m.get(4))?.as_str().to_string();
    let segments: Vec<&str> = m[5].split('/').collect();
    let package = segments[segments.len() - 2..].join("/");
    Some((user, host, package))
}

fn add_repo(out: &Out, url: Option<String>) -> bool {
    let Some(url) = url.or_else(|| prompt::text("What is the SSH URL of the private repository?"))
    else {
        out.error("The SSH URL is required.");
        return false;
    };

    let Some((user, host, package)) = parse_ssh_url(&url) else {
        out.error("Invalid SSH URL. Expected format: git@github.com:vendor/repo.git");
        return false;
    };

    let can_access = out
        .task(
            &format!("Checking SSH access to <comment>{url}</comment>"),
            || {
                run_quiet("git", &["ls-remote", "--heads", &url])
                    .then_some(())
                    .ok_or(())
            },
        )
        .is_ok();

    if !can_access {
        out.error(&format!("Cannot access {url} via SSH."));
        out.plain("  Set up an SSH key and try again:");
        out.plain("    1. <comment>ssh-keygen -t ed25519 -C \"you@example.com\"</comment>");
        out.plain(&format!(
            "    2. Add <comment>~/.ssh/id_ed25519.pub</comment> to your {host} account (GitHub: https://github.com/settings/keys)"
        ));
        out.plain(&format!(
            "    3. Test it: <comment>ssh -T {user}@{host}</comment>"
        ));
        return false;
    }

    // The git driver has no dist archives, so Composer always clones over SSH (no HTTPS token needed).
    // `<type> <url>` writes the same {"type":"git","url":...} as a JSON argument, without
    // JSON quotes that composer.bat mangles on Windows.
    let key = format!("repositories.{}", package.replace('/', "--"));
    if !run_quiet("composer", &["config", "--global", &key, "git", &url]) {
        out.error("Failed to register the repository in the global Composer config.");
        return false;
    }

    out.info(&format!(
        "Repository <comment>{url}</comment> registered in the global Composer config."
    ));
    out.plain("  Create your application with:");
    out.plain(&format!(
        "    <comment>filakit new my-app --kit={package}</comment>"
    ));
    true
}

/// Run a command with its output discarded; false on failure or after 120 s.
fn run_quiet(name: &str, args: &[&str]) -> bool {
    let Ok(mut child) = Process::new(program(name))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                return false;
            }
        }
    }
}

/// Windows only finds `.exe` files by bare name; `laravel` and `composer` are
/// `.bat` shims there, so look them up on PATH like a shell would.
fn program(name: &str) -> PathBuf {
    if cfg!(windows) {
        let paths = std::env::var_os("PATH").unwrap_or_default();
        for dir in std::env::split_paths(&paths) {
            for ext in ["exe", "bat", "cmd", "com"] {
                let candidate = dir.join(format!("{name}.{ext}"));
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
    }
    PathBuf::from(name)
}

fn self_update(out: &Out, check: bool) -> bool {
    let current = env!("CARGO_PKG_VERSION");
    out.info(&format!("Current version: <comment>{current}</comment>"));

    let releases = match self_update::backends::github::Update::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name("filakit")
        .current_version(current)
        .build()
        .and_then(|u| u.get_latest_release())
    {
        Ok(r) => r,
        Err(e) => {
            out.error(&format!("Failed to fetch latest release from GitHub: {e}"));
            return false;
        }
    };
    let Some(release) = releases.latest() else {
        out.error("Invalid release data from GitHub.");
        return false;
    };
    let latest = release.version().trim_start_matches('v').to_string();

    if !self_update::version::bump_is_greater(current, &latest).unwrap_or(false) {
        out.info("You are already using the latest version.");
        return true;
    }
    out.info(&format!(
        "A new version is available: <comment>{latest}</comment>"
    ));
    if check {
        return true;
    }

    let target = self_update::get_target();
    let ext = if cfg!(windows) { "zip" } else { "tar.gz" };
    let asset_name = format!("{REPO_NAME}-{latest}-{target}.{ext}");
    let Some(asset) = release.assets().iter().find(|a| a.name() == asset_name) else {
        out.error(&format!(
            "Release asset {asset_name} not found in the latest release."
        ));
        return false;
    };

    let result = (|| -> Result<(), String> {
        let tmp = std::env::temp_dir().join(format!("filakit_{}", std::process::id()));
        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let archive = tmp.join(&asset_name);
        out.task("Downloading update", || {
            let mut file = std::fs::File::create(&archive).map_err(|e| e.to_string())?;
            self_update::Download::from_url(asset.download_url())
                .request_header("Accept", "application/octet-stream")
                .download_to(&mut file)
                .map_err(|e| format!("Failed to download the update: {e}"))
        })?;
        let bin = format!("filakit{}", std::env::consts::EXE_SUFFIX);
        let replaced = out.task("Replacing binary", || {
            self_update::Extract::from_source(&archive)
                .extract_file(&tmp, &bin)
                .map_err(|e| format!("Failed to extract the update: {e}"))?;
            self_replace::self_replace(tmp.join(&bin))
                .map_err(|e| format!("Failed to replace the binary: {e}"))
        });
        let _ = std::fs::remove_dir_all(&tmp);
        replaced
    })();

    if let Err(e) = result {
        out.error(&e);
        return false;
    }
    println!();
    out.info(&format!(
        "Successfully updated to <comment>{latest}</comment>."
    ));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(url: &str) -> Option<(String, String, String)> {
        parse_ssh_url(url)
    }

    fn ok(user: &str, host: &str, package: &str) -> Option<(String, String, String)> {
        Some((user.into(), host.into(), package.into()))
    }

    #[test]
    fn parses_scp_style_urls() {
        assert_eq!(
            parse("git@github.com:vendor/my-skeleton.git"),
            ok("git", "github.com", "vendor/my-skeleton")
        );
        assert_eq!(
            parse("git@gitlab.com:group/sub/kit"),
            ok("git", "gitlab.com", "sub/kit")
        );
    }

    #[test]
    fn parses_ssh_scheme_urls_with_user_and_port() {
        assert_eq!(
            parse("ssh://deploy@example.com:2222/vendor/kit.git"),
            ok("deploy", "example.com", "vendor/kit")
        );
        assert_eq!(
            parse("ssh://git@gitlab.com/vendor/my-skeleton/"),
            ok("git", "gitlab.com", "vendor/my-skeleton")
        );
    }

    #[test]
    fn rejects_non_ssh_urls() {
        assert_eq!(parse("https://github.com/vendor/my-skeleton.git"), None);
        assert_eq!(parse("git@github.com:repo-only.git"), None);
    }

    fn args(argv: &[&str]) -> NewArgs {
        let cli = Cli::try_parse_from([&["filakit", "new", "app"], argv].concat()).unwrap();
        match cli.command {
            Some(Command::New(a)) => a,
            _ => unreachable!(),
        }
    }

    #[test]
    fn forwards_installer_options() {
        assert!(extra_args(&args(&[])).is_empty());
        assert_eq!(
            extra_args(&args(&["--force", "--pest", "--git"])),
            ["--git", "--pest", "--force"]
        );
        assert_eq!(
            extra_args(&args(&["--github=public", "--organization", "my-org"])),
            ["--github=public", "--organization=my-org"]
        );
        assert_eq!(extra_args(&args(&["--github"])), ["--github"]);
        assert_eq!(
            extra_args(&args(&["-f", "--database=pgsql"])),
            ["--force", "--database=pgsql"]
        );
    }
}
