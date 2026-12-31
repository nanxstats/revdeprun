---
icon: lucide/workflow
---

# Workflow

revdeprun completes all environment provisioning before running
`xfun::rev_check()`, so the checking phase runs against a prepared library.

## Phase 1: Provision and prepare

```mermaid
flowchart LR
    Start([Input]) --> Setup[Prepare workspace]
    Setup --> CheckR{--skip-r-install?}

    CheckR -->|No| Provision[Resolve R version<br/>Install R and document<br/>tools if needed]
    CheckR -->|Yes| Ready[Use system toolchain]
    Provision --> Ready[Toolchain ready]
    Ready --> PrepRepo{Repository<br/>type}

    PrepRepo -->|Git URL| Clone[git clone]
    PrepRepo -->|Local dir| UseLocal[Use as is]
    PrepRepo -->|.tar.gz| Extract[Extract]

    Clone --> Next([To Phase 2])
    UseLocal --> Next
    Extract --> Next

    style Start fill:#f4cccc
    style Next fill:#f4cccc
    style Setup fill:#fce5cd
    style CheckR fill:#fce5cd
    style Provision fill:#d9ead3
    style Ready fill:#d9ead3
    style PrepRepo fill:#fce5cd
    style Clone fill:#fff2cc
    style UseLocal fill:#fff2cc
    style Extract fill:#fff2cc
```

`src/lib.rs` runs Phase 1 using the following modules:

- `src/workspace.rs`: creates workspace directories.
- `src/r_version.rs`: resolves an R version specifier to an installer URL.
- `src/r_install.rs`: installs R and document tools, or reuses an installed
  toolchain.
- `src/revdep.rs`: clones a Git URL, extracts a tarball, or prepares a local
  directory.

## Phase 2: Install dependencies and check

```mermaid
flowchart LR
    Start([From Phase 1]) --> ResolveSys[Resolve system<br/>requirements]
    ResolveSys --> InstallSys[Install apt<br/>packages]
    InstallSys --> PreInstall[Preinstall binaries<br/>into revdep/library/]
    PreInstall --> RunCheck[xfun::rev_check#40;#41;<br/>parallel checks]

    RunCheck --> Output1[revdep/library/]
    RunCheck --> Output2[00check_diffs.md<br/>00check_diffs.html]
    RunCheck --> Output3[*.Rcheck/<br/>*.Rcheck2/]

    Output1 --> End([Complete])
    Output2 --> End
    Output3 --> End

    style Start fill:#f4cccc
    style End fill:#f4cccc
    style ResolveSys fill:#fce5cd
    style InstallSys fill:#d9ead3
    style PreInstall fill:#fce5cd
    style RunCheck fill:#c9daf8
    style Output1 fill:#fff2cc
    style Output2 fill:#fff2cc
    style Output3 fill:#fff2cc
```

Phase 2 relies on two modules:

- `src/sysreqs.rs`: resolves and installs Linux system requirements for all
  reverse dependencies.
- `src/revdep.rs`: assembles deterministic R scripts to install dependencies
  and run `xfun::rev_check()`.

## Result bundling

`revdeprun bundle` is a separate subcommand rather than part of the check so
you can inspect the summary first and skip bundling when there is nothing to
review. Implemented in `src/bundle.rs`, it collects the files that
`xfun::rev_check()` writes in the package directory (see `R/revcheck.R` in the
xfun package):

- `00check_diffs.md` and `00check_diffs.html`: summary reports from
  `xfun::compare_Rcheck()`.
- `*.Rcheck/`: `R CMD check` output against the CRAN version of your package.
- `*.Rcheck2/`: `R CMD check` output against your development version.

`xfun::rev_check()` deletes `*.Rcheck` directories for passing checks, so these
directories only exist for reverse dependencies with problems. The bundle
excludes package sources, `revdep/library/`, the `tarball/` download cache, and
the transient `library-cran/` directory.

revdeprun writes the `.tar.zst` archive directly with the `tar` and `zstd`
crates, so the cloud instance needs no extra tools. Entries are written in
sorted order under a single root directory named after the bundle file, and
compression uses all available CPU cores. The command writes to a temporary
file and renames it on completion so an interrupted run doesn't leave a partial
archive. The completion message prints an `scp` command for copying the bundle.
revdeprun reads the instance address from `SSH_CONNECTION` when it is a public
IP and prints a `HOST` placeholder otherwise, because instances behind NAT only
see their private address.

## Script assembly

The R code that revdeprun runs lives in `.R` files under `assets/r/` rather
than in Rust string literals, so standard R tools can lint and edit it
directly:

- `sysreqs.R`: resolves system requirements and prints them as JSON.
- `revdep-prelude.R`: configures the workspace, library paths, parallelism, and
  pak installation helpers shared by the install and run scripts.
- `revdep-install.R`: installs your package, its dependencies, and its reverse
  dependencies into `revdep/library/`.
- `revdep-run.R`: runs `xfun::rev_check()`.
- `patch-pkgdepends.R`: patches the pkgdepends install scheduler and adds P3M
  rate limiting; written to the workspace and sourced by both revdep scripts.

`src/r_scripts.rs` embeds these files into the binary at compile time with
`include_str!`, so a missing file fails the build and the installed binary
needs no external script files on disk. Rust manages configuration and process
orchestration: for each run, it writes a short block of R assignments (the
package path, worker count, connection budget, Ubuntu codename, pkgdepends
patch path, and shared P3M rate limit state file path), prepends it to the
static R files in order, and writes the assembled script to a temporary file
for `Rscript`. There is no templating step. The `.R` files reference the
variables defined in the configuration block and list their expected variables
in a header comment. Both the install and check scripts receive the same state
file path so pak and xfun downloads share one P3M request budget.

## Workspace layout

By default, revdeprun uses the following workspace paths:

- Remote repositories clone next to your current directory.
- Temporary files go in `./revdeprun-work/`.

When you pass `--work-dir`, both clones and temporary files go under that
directory.
