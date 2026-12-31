---
icon: lucide/terminal
---

# CLI usage

`revdeprun` exposes a small set of flags and uses default settings for P3M
binary repositories, dependency installation, and parallelism.

## Synopsis

```text
revdeprun [OPTIONS] <REPOSITORY>
revdeprun bundle [OPTIONS] [PACKAGE_DIR]
```

The first form runs a reverse dependency check. The `bundle` subcommand packs
check results for transfer; see the [Bundle](#bundle) section of this page.

## Options

The following table lists the options accepted by `revdeprun`:

| Name | Description | Default |
|------|-------------|---------|
| `--r-version <R_VERSION>` | R version to install | `release` |
| `--num-workers <N>` | Parallel workers for `xfun::rev_check()` | All CPU cores |
| `--work-dir <WORK_DIR>` | Workspace directory for clones and temporary files | Current directory |
| `--skip-r-install` | Skip R version resolution, R installation, and document tools; reuse R on `PATH` | Disabled |

## Inputs

You can pass the target R package as a Git URL, a local directory, or a source
tarball.

### Git URL

```bash
revdeprun https://github.com/nanxstats/ggsci.git
```

`revdeprun` clones the repository with `--depth 1` into the workspace clone
root (your current directory by default, or the `--work-dir` directory).

### Local directory

```bash
revdeprun ~/packages/ggsci
```

`revdeprun` uses the directory as is and creates `revdep/` inside it.

### Source tarball

```bash
revdeprun ~/packages/ggsci_4.0.0.tar.gz
```

`revdeprun` extracts the tarball into the workspace temporary directory
(`./revdeprun-work/` by default, or `--work-dir`) and runs the check there.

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
revdeprun https://github.com/nanxstats/ggsci.git
```

To detach while checks continue, press **Ctrl+b**, release both keys, then
press **d**. You can then disconnect from SSH. After reconnecting to the same
instance as the same user, reattach to see progress:

```bash
tmux attach-session -t revdeprun
```

Keep the remote instance running until checks finish. A tmux session doesn't
survive a reboot or instance shutdown.

## Bundle

```text
revdeprun bundle [OPTIONS] [PACKAGE_DIR]
```

The following table lists the arguments and options for `revdeprun bundle`:

| Name | Description | Default |
|------|-------------|---------|
| `[PACKAGE_DIR]` | Package directory where `xfun::rev_check()` ran | `.` |
| `-o, --output <FILE>` | Output archive path, or a directory to write the default filename into | `<package>-revdep.tar.zst` next to the package directory |

`revdeprun bundle` collects the review files from `xfun::rev_check()`
(`00check_diffs.md`, `00check_diffs.html`, `*.Rcheck/`, and `*.Rcheck2/`) into
a single `.tar.zst` archive, then prints `scp` and `tar` commands to stderr
even when stderr is not a terminal. The output path must sit outside the check
result directories (including their symlink aliases). The command doesn't
overwrite existing files and exits with an error if the directory contains no
results. Pass the package directory printed at the end of the check:

```bash
revdeprun bundle ggsci
```

For the full transfer workflow, see
[Transfer results](results.md#transfer-results).

## Repository edits

`revdeprun` leaves your package sources untouched except for two changes
required by the check:

- Creates `revdep/` to hold the library for running reverse dependency checks.
- Appends `^revdep$` to `.Rbuildignore` if absent so building the package
  doesn't include the `revdep/` directory.
