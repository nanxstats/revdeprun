---
icon: lucide/download
---

# Install

revdeprun targets Ubuntu LTS cloud instances. Make sure your instance meets the
following requirements:

- Ubuntu 22.04, 24.04, 26.04, or a newer LTS release.
- `git` on `PATH`.
- `sudo` access to install R and system requirements.
- Internet access to download CRAN metadata, R installers, and packages.

## Install Rust

Install Rust and load its environment into your current shell:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

The `source` command adds Cargo's default binary directory, `$HOME/.cargo/bin`,
to `PATH` in Bash or Zsh so you can continue in the same terminal. In Bash,
`source ~/.bashrc` also works if that file loads Cargo's environment.

## Install build tools

Install the C compiler and linker required to build Rust crates and source R
packages:

```bash
sudo apt-get update && sudo apt-get install -y build-essential
```

## Install revdeprun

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

For checks over SSH, [start a tmux session](cli.md#monitor-long-checks-with-tmux)
on the remote instance before running `revdeprun`.

## Raise file descriptor limits

On instances with many CPU cores, parallel downloads and package installations
can hit the open file descriptor limit. Raise the limit in your shell before
starting a check:

```bash
ulimit -n 10240
```
