![filakit-rust](banners/filakit-rust.png)

# filakit-rust

Scaffold Laravel applications with **Filakit starter kits** (Filament v3, v4 and v5): pick a kit, and `filakit` runs `laravel new --using=<kit>` for you. Private kits work too, registered once over SSH.

```console
> filakit new my-app --kit=jeffersongoncalves/filakitv5 --git --pest --pnpm
```

It replaces [filakit-cli](https://github.com/jeffersongoncalves/filakit-cli), the PHP version: same `filakit` command, one native binary, no PHP needed to run it.

## Requirements

- The [Laravel installer](https://laravel.com/docs/installation) on your `PATH` (`composer global require laravel/installer`), used by `filakit new`.
- `git` and `composer` for `filakit add-repo`.

## Install

**Scoop**

```console
scoop bucket add filakit-rust https://github.com/jeffersongoncalves/filakit-rust
scoop install filakit-rust
```

**winget**

```console
winget install JeffersonGoncalves.FilakitRust
```

**Cargo**

```console
cargo install jeffersongoncalves-filakit-rust
```

**Download**: grab the archive for your machine from [Releases](https://github.com/jeffersongoncalves/filakit-rust/releases) (`x86_64-pc-windows-msvc` for most PCs, `aarch64-pc-windows-msvc` for ARM) and put `filakit.exe` in a folder on your `PATH`. Linux (static musl) and macOS builds are there too.

If you had the PHP version, run `composer global remove jeffersongoncalves/filakit-cli` first so the two `filakit` commands don't clash.

## Usage

### `filakit new`: create an application

```console
filakit new                 # asks for the name, the Filament version and the kit
filakit new my-app          # asks for the Filament version and the kit
filakit new my-app --filament=v4                       # asks only for the kit
filakit new my-app --kit=jeffersongoncalves/filakitv5  # no questions
```

Every Laravel installer option below is forwarded as given:

| Option                  | Description                                             |
|-------------------------|---------------------------------------------------------|
| `--kit=PACKAGE`         | The starter kit package to use                          |
| `--filament=VERSION`    | The Filament version (`v3`, `v4`, `v5`)                 |
| `--git`                 | Initialize a Git repository                             |
| `--github[=VISIBILITY]` | Create a GitHub repository (`private` or `public`)      |
| `--branch=NAME`         | Default branch for the repository                       |
| `--organization=ORG`    | GitHub organization for the repository                  |
| `--database=DRIVER`     | Database driver (`mysql`, `sqlite`, `pgsql`, `mariadb`) |
| `--pest`                | Install Pest testing framework                          |
| `--npm`                 | Use npm as the package manager                          |
| `--pnpm`                | Use pnpm as the package manager                         |
| `--bun`                 | Use Bun as the package manager                          |
| `--yarn`                | Use Yarn as the package manager                         |
| `--boost`               | Install Laravel Boost                                   |
| `-f`, `--force`         | Force install even if the directory already exists      |

Under the hood: `laravel new my-app --using=<kit> -n <options>`.

### `filakit kits`: list the starter kits

```console
filakit kits
filakit kits --filament=v5
```

### `filakit add-repo`: private starter kits (SSH)

Register a private starter kit repository once, then use it like any other kit:

```console
filakit add-repo git@github.com:vendor/my-skeleton.git
filakit new my-app --kit=vendor/my-skeleton
```

`add-repo` checks SSH access (`git ls-remote`) and, if it works, adds the repository to your global Composer config as `{"type":"git","url":"..."}`, so Composer always clones it over SSH (no GitHub token needed). Both `git@host:vendor/repo.git` and `ssh://user@host:port/vendor/repo.git` are accepted. If access fails, it prints the steps to create and register an SSH key.

### `filakit self-update`

```console
filakit self-update           # download the latest release and replace filakit
filakit self-update --check   # only check
```

If you installed with Scoop, winget or Cargo, update through them instead so they keep track of the version.

### Exit codes

| Code | |
|------|--|
| 0 | success |
| 1 | failure (no kits for the version, invalid SSH URL, no SSH access, `laravel new` or `composer config` failed) or a usage error |

<!-- STARTERKITS:START -->
## Available Starter Kits

### Filament v5

| Kit | Package |
|-----|--------|
| Base Kit v5 | `filakitphp/basev5` |
| Fila Kit v5 | `jeffersongoncalves/filakitv5` |
| Native Kit v5 | `jeffersongoncalves/nativekitv5` |
| Mobile Kit v5 | `jeffersongoncalves/mobilekitv5` |
| Team Kit v5 | `jeffersongoncalves/teamkitv5` |
| Service Desk Kit v5 | `jeffersongoncalves/servicedeskkitv5` |
| Help Desk Kit v5 | `jeffersongoncalves/helpdeskkitv5` |
| Evolution Kit v5 | `jeffersongoncalves/evolutionkitv5` |
| MFA Kit v5 | `jeffersongoncalves/mfakitv5` |
| FilaFlux Kit v5 | `jeffersongoncalves/filafluxkitv5` |
| Editorial Theme Kit v5 | `jeffersongoncalves/editorialthemev5` |
| LGPD Kit v5 | `jeffersongoncalves/lgpdkitv5` |
| GDPR Kit v5 | `jeffersongoncalves/gdprkitv5` |
| CCPA Kit v5 | `jeffersongoncalves/ccpakitv5` |
| US Privacy Kit v5 | `jeffersongoncalves/usprivacykitv5` |
| Quebec Kit v5 | `jeffersongoncalves/quebeckitv5` |

### Filament v4

| Kit | Package |
|-----|--------|
| Base Kit v4 | `filakitphp/basev4` |
| Fila Kit v4 | `jeffersongoncalves/filakitv4` |
| Native Kit v4 | `jeffersongoncalves/nativekitv4` |
| Mobile Kit v4 | `jeffersongoncalves/mobilekitv4` |
| Team Kit v4 | `jeffersongoncalves/teamkitv4` |
| Service Desk Kit v4 | `jeffersongoncalves/servicedeskkitv4` |
| Help Desk Kit v4 | `jeffersongoncalves/helpdeskkitv4` |
| Evolution Kit v4 | `jeffersongoncalves/evolutionkitv4` |
| MFA Kit v4 | `jeffersongoncalves/mfakitv4` |
| Editorial Theme Kit v4 | `jeffersongoncalves/editorialthemev4` |
| LGPD Kit v4 | `jeffersongoncalves/lgpdkitv4` |
| GDPR Kit v4 | `jeffersongoncalves/gdprkitv4` |
| CCPA Kit v4 | `jeffersongoncalves/ccpakitv4` |
| US Privacy Kit v4 | `jeffersongoncalves/usprivacykitv4` |
| Quebec Kit v4 | `jeffersongoncalves/quebeckitv4` |

### Filament v3

| Kit | Package |
|-----|--------|
| Base Kit v3 | `filakitphp/basev3` |
| Fila Kit v3 | `jeffersongoncalves/filakit` |
| Native Kit v3 | `jeffersongoncalves/nativekit` |
| Mobile Kit v3 | `jeffersongoncalves/mobilekit` |
| Team Kit v3 | `jeffersongoncalves/teamkit` |
| Service Desk Kit v3 | `jeffersongoncalves/servicedeskkitv3` |
| Help Desk Kit v3 | `jeffersongoncalves/helpdeskkitv3` |
| Editorial Theme Kit v3 | `jeffersongoncalves/editorialthemev3` |
| LGPD Kit v3 | `jeffersongoncalves/lgpdkitv3` |
| GDPR Kit v3 | `jeffersongoncalves/gdprkitv3` |
| CCPA Kit v3 | `jeffersongoncalves/ccpakitv3` |
| US Privacy Kit v3 | `jeffersongoncalves/usprivacykitv3` |
| Quebec Kit v3 | `jeffersongoncalves/quebeckitv3` |
<!-- STARTERKITS:END -->

The kit list is built into the binary. When the [source list](https://raw.githubusercontent.com/jeffersongoncalves/jeffersongoncalves/refs/heads/master/plugins.json) changes, a GitHub Action rebuilds it and publishes a new release.

## Development

```console
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release      # target/release/filakit(.exe)
```

Releases: bump `version` in `Cargo.toml`, commit, then push a tag with the same version (`git tag 0.2.0 && git push origin 0.2.0`). The workflow builds every target, publishes the release with all archives, and updates the Scoop manifest.

## License

MIT. See [LICENSE.md](LICENSE.md).
