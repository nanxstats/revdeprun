---
icon: lucide/layers
---

# System requirements

On Linux, R packages often depend on system libraries such as `libcurl`,
`libxml2`, and `libssl`. Installing system requirements one package at a time
adds repeated `apt` overhead and can cause inconsistent failures across
parallel workers. revdeprun resolves system requirements for the entire reverse
dependency set up front and installs them in bulk.

## Resolution steps

`assets/r/sysreqs.R` and `src/sysreqs.rs` resolve and install system packages
in four steps:

1. In the package directory, `assets/r/sysreqs.R` finds the reverse
   dependencies using `available.packages()` and
   `tools::package_dependencies(reverse = TRUE)`.
2. The script calls `pak::pkg_sysreqs(revdeps, sysreqs_platform = "ubuntu")`.
3. The script prints a JSON payload containing `apt` install commands
   (`install_scripts`) and postinstall shell commands (`post_install`).
4. `src/sysreqs.rs` parses the JSON and runs each command with `sudo`.

## Bulk installation benefits

- Running `apt-get` once for the full dependency set avoids repeated package
  index updates and individual installs for every package.
- Installing system libraries before R package builds reduces missing header
  and shared library failures.
- Completing OS setup before `xfun::rev_check()` keeps check failures tied to R
  code rather than missing system packages.
