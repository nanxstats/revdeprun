# revdeprun

[![crates.io version](https://img.shields.io/crates/v/revdeprun)](https://crates.io/crates/revdeprun)
[![CI tests](https://github.com/nanxstats/revdeprun/actions/workflows/ci.yml/badge.svg)](https://github.com/nanxstats/revdeprun/actions/workflows/ci.yml)
[![Documentation](https://github.com/nanxstats/revdeprun/actions/workflows/docs.yml/badge.svg)](https://nanx.me/revdeprun/)

revdeprun automates reverse dependency checks for R packages on Ubuntu.
In one command, it installs R and document tools (Quarto, pandoc, and
TinyTeX), installs Linux system requirements, preinstalls package binaries from
Posit Public Package Manager (P3M), and runs `xfun::rev_check()`.

Use it on disposable cloud instances where you want repeatable, isolated
checks without manual setup.

## Install revdeprun

### Prerequisites

Install Rust and load its environment into your current shell:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

The `source` command adds Cargo's default binary directory, `$HOME/.cargo/bin`,
to `PATH` in Bash or Zsh so you can continue in the same terminal.

Install a C compiler and linker:

```bash
sudo apt-get update && sudo apt-get install -y build-essential
```

### Install with Cargo

Install the stable release from crates.io:

```bash
cargo install revdeprun
```

Or install the development version from GitHub:

```bash
cargo install --git https://github.com/nanxstats/revdeprun.git
```

Cargo installs `revdeprun` into `$HOME/.cargo/bin`, which is already on `PATH`.
Verify the installation in your current shell:

```bash
revdeprun --version
```

## Requirements

revdeprun targets Ubuntu and requires the following environment:

- Operating system: Ubuntu 22.04, 24.04, 26.04, or a newer LTS release.
- Version control: `git` on `PATH`.
- Network access: internet access to download R, R packages, and repository metadata.
- Elevated privileges: `sudo` access to install R and system requirements.

## Security

> [!IMPORTANT]
> Never run `revdeprun` on your local machine or any environment with sensitive data.
> Reverse dependency checks execute arbitrary third-party R code, download
> dependencies from external repositories, and install system packages with `sudo`.
> Always run `revdeprun` in a temporary, isolated environment such as a disposable
> cloud instance or container that you destroy after use.
>
> For complete security guidelines, see
> [SECURITY.md](https://github.com/nanxstats/revdeprun/blob/main/SECURITY.md).

## Usage

Pass a Git repository URL, local directory, or source package tarball
(`.tar.gz`) to `revdeprun`:

```bash
revdeprun https://github.com/YOUR-USERNAME/YOUR-REPOSITORY.git
```

By default, `revdeprun` performs the following steps:

- Resolves and installs the release version of R for Ubuntu, along with Quarto,
  pandoc, and TinyTeX.
- Resolves and installs Linux system requirements for all reverse dependencies
  in one pass.
- Preinstalls dependencies for checking reverse dependencies from the Posit
  Public Package Manager (P3M) binary repository into `revdep/library/`.
- Runs `xfun::rev_check()` across all available CPU cores.
- Writes summary reports only when check results differ between CRAN and your
  development version.

### CLI options

```
Usage: revdeprun [OPTIONS] <REPOSITORY>
       revdeprun <COMMAND>

Commands:
  bundle  Bundle check results into a .tar.zst archive for transfer
  help    Print this message or the help of the given subcommand(s)

Arguments:
  <REPOSITORY>
          Git URL, local directory, or source package tarball (.tar.gz) for the target R package

Options:
      --r-version <R_VERSION>
          R version to install (for example, release, 4.6.2, or oldrel-1)
          [default: release]

      --num-workers <N>
          Number of parallel workers for xfun::rev_check() (defaults to all CPU cores)

      --work-dir <WORK_DIR>
          Workspace directory for cloned repositories and temporary files

      --skip-r-install
          Skip R version resolution and installation, and reuse R on PATH

  -h, --help
          Print help

  -V, --version
          Print version
```

## Examples

Run a check on a remote repository:

```bash
revdeprun https://github.com/YOUR-USERNAME/YOUR-REPOSITORY.git
```

Specify an [R version](https://github.com/r-lib/actions/tree/v2-branch/setup-r#inputs)
and worker count:

```bash
revdeprun --r-version devel --num-workers 48 \
  https://github.com/YOUR-USERNAME/YOUR-REPOSITORY.git
```

Use a custom workspace and SSH authentication:

```bash
revdeprun --work-dir /data/workspace \
  git@github.com:YOUR-USERNAME/YOUR-REPOSITORY.git
```

Check a local directory:

```bash
revdeprun ~/workspace/YOUR-REPOSITORY
```

Check a local source package tarball:

```bash
revdeprun ~/packages/YOURPACKAGE_1.2.3.tar.gz
```

Reuse an installed R toolchain:

```bash
revdeprun --skip-r-install https://github.com/YOUR-USERNAME/YOUR-REPOSITORY.git
```

This flag skips the R-hub version API and R installation. `R` and `Rscript`
must already be on `PATH`, and `revdeprun` ignores `--r-version`. It also skips
Quarto, pandoc, and TinyTeX installation, so install any document tools you
need in advance.

Debian is not officially supported, though R installation may work. If the
R-hub API doesn't recognize the detected Debian release, `revdeprun` tries
older Debian releases in order and uses the first compatible installer.

## Monitor long checks with tmux

Reverse dependency checks can take hours to complete. Run them inside
[tmux](https://github.com/tmux/tmux/wiki/Getting-Started) on the remote Ubuntu
instance so they keep running if your SSH connection drops or your local
computer sleeps.

After connecting over SSH, install tmux and create a named session on the
remote instance:

```bash
sudo apt-get update && sudo apt-get install -y tmux
tmux new-session -s revdeprun
```

Inside that session, start your check:

```bash
revdeprun https://github.com/YOUR-USERNAME/YOUR-REPOSITORY.git
```

To detach while checks continue, press **Ctrl+b**, release both keys, then
press **d**. You can then disconnect from SSH. After reconnecting to the same
instance as the same user, reattach to see progress:

```bash
tmux attach-session -t revdeprun
```

Keep the remote instance running until checks finish. A tmux session doesn't
survive a reboot or instance shutdown.

## Transfer results

Cloud instances are often billed by the minute, so you want check results off
the machine as soon as a run finishes. `revdeprun bundle` packs the review
files from `xfun::rev_check()` into a single `.tar.zst` archive:

- `00check_diffs.md` and `00check_diffs.html`: summary of reverse dependencies
  whose check results differ between the CRAN and development versions of your
  package.
- `*.Rcheck/` and `*.Rcheck2/`: `R CMD check` output for each reverse
  dependency with problems.

`revdeprun bundle` excludes package sources, `revdep/library/`, and downloaded
`tarball/` sources. Pass the `repository:` directory printed in the final
summary (for a Git URL, the clone in your current directory):

```bash
revdeprun bundle YOUR-REPOSITORY
```

`revdeprun` writes the archive next to the package directory as
`<package>-revdep.tar.zst` and prints `scp` and `tar` commands to paste on your
local machine:

```bash
scp ubuntu@HOST:/home/ubuntu/YOUR-REPOSITORY-revdep.tar.zst .
tar -xf YOUR-REPOSITORY-revdep.tar.zst
```

`revdeprun` prints the summary and transfer commands to stderr, including in
noninteractive SSH sessions and when stderr is redirected to a log file. It
fills in the username, absolute path, and instance address when the SSH session
exposes a public IP; otherwise replace `HOST` with the address you connect to.
Both GNU `tar` (1.31 or later) and macOS `tar` extract `.tar.zst` archives
using the `zstd` command. If extraction fails, install `zstd`
(`brew install zstd` on macOS or `sudo apt-get install zstd` on Ubuntu).
Extracting the archive creates a single directory named after the bundle file.

Pass `--output` to choose a different filename or output directory. The output
path must be outside the `*.Rcheck/` and `*.Rcheck2/` directories (including
through symlinks), and `revdeprun bundle` doesn't overwrite existing files. If
the package directory contains no results (for example, when the check found no
problems to review), the command exits with an error.

```
Usage: revdeprun bundle [OPTIONS] [PACKAGE_DIR]

Arguments:
  [PACKAGE_DIR]
          Package directory where xfun::rev_check() ran (contains *.Rcheck/ and 00check_diffs.*)
          [default: .]

Options:
  -o, --output <FILE>
          Output archive path (.tar.zst), or a directory to write the default filename into

  -h, --help
          Print help
```

## Workflow

`revdeprun` runs in two phases: setting up the environment and target package,
then installing dependencies and running `xfun::rev_check()`.

### Phase 1: Environment setup

<img src="https://github.com/nanxstats/revdeprun/raw/main/assets/workflow-phase-1.svg" alt="Workflow diagram for Phase 1: environment setup">

### Phase 2: Dependency installation and reverse dependency checking

<img src="https://github.com/nanxstats/revdeprun/raw/main/assets/workflow-phase-2.svg" alt="Workflow diagram for Phase 2: dependency installation and reverse dependency checking">

## License

MIT
