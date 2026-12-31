---
icon: lucide/house
---

# revdeprun

[![crates.io version](https://img.shields.io/crates/v/revdeprun)](https://crates.io/crates/revdeprun)
[![CI tests](https://github.com/nanxstats/revdeprun/actions/workflows/ci.yml/badge.svg)](https://github.com/nanxstats/revdeprun/actions/workflows/ci.yml)
[![Documentation](https://github.com/nanxstats/revdeprun/actions/workflows/docs.yml/badge.svg)](https://nanx.me/revdeprun/)

revdeprun is a Rust CLI that installs R on Ubuntu and runs reverse dependency
checks for an R package in one command. It is designed for disposable cloud
instances where you want repeatable check runs without manual setup.

## Quick start

After connecting to a fresh Ubuntu LTS cloud instance over SSH, install the
prerequisites and start a tmux session so checks continue after you disconnect:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
sudo apt-get update && sudo apt-get install -y build-essential tmux
cargo install revdeprun
tmux new-session -s revdeprun
```

Inside the tmux session, start your check:

```bash
revdeprun https://github.com/YOUR-USERNAME/YOUR-REPOSITORY.git
```

Detach with **Ctrl+b**, release both keys, then press **d**. After reconnecting
over SSH to the same instance as the same user, run
`tmux attach-session -t revdeprun` to return. For details, see
[Monitor long checks with tmux](guide/cli.md#monitor-long-checks-with-tmux).

## Overview

Reverse dependency checks test your package by running `R CMD check` on every
package that depends on it. For a small set of reverse dependencies, you can
run `{revdepcheck}` or `xfun::rev_check()` locally. Once a package has hundreds
or thousands of reverse dependencies, most of the work goes into provisioning a
clean cloud instance repeatedly, installing dependencies from binaries instead
of compiling everything from source, and keeping the run going when individual
downloads or package builds fail.

revdeprun handles that setup by targeting disposable Ubuntu LTS cloud
instances, where you can pay for high CPU capacity during a check and delete
the instance when you finish.

## Workflow summary

In one command, revdeprun performs the following steps:

- Installs or reuses a specific R version.
- Installs common tooling needed by `R CMD check` (Quarto, pandoc, and TinyTeX).
- Resolves and installs Linux system requirements for the full reverse
  dependency set.
- Preinstalls R package dependencies, using binaries when available.
- Runs `xfun::rev_check()` for parallel reverse dependency checking.

## Rust CLI

Shipping as a Rust CLI makes setup on a fresh instance predictable. You get a
single executable with clear error messages, a clean split between process
orchestration (Rust) and checking scripts (R), and a test suite that runs
without R installed.

## Goals and scope

revdeprun focuses on the following goals:

- Run a full check on a clean cloud instance with one command.
- Keep runs fast by default with binary packages, parallelism, and tuned HTTP
  connections.
- Keep runs repeatable and isolated inside the target package workspace.

The following items are out of scope:

- Running safely on machines with secrets. Reverse dependency checks execute
  untrusted code by design.
- Supporting every Linux distribution. Ubuntu LTS is the target platform.
- Replacing `{revdepcheck}` or `{xfun}`. revdeprun orchestrates `xfun::rev_check()`.
