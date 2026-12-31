# Security policy

## Overview

**revdeprun executes untrusted third-party code with root privileges by design.**

Automating reverse dependency checks for R packages requires running arbitrary
code from CRAN packages and installing system dependencies with `sudo`. Never
run `revdeprun` in an environment that contains sensitive data.

## Security model

revdeprun requires the following environment conditions, and treats all reverse
dependencies as potentially malicious:

1. **Disposable execution environment**: temporary instances that you destroy after use.
2. **No sensitive data**: no credentials, keys, or confidential files.
3. **Root access**: `sudo` privileges to install R and system packages.
4. **Network access**: internet access to download packages and metadata from external sources.

## Security risks

### Arbitrary code execution

revdeprun runs untrusted R code without sandboxing:

- Downloads and installs CRAN packages from reverse dependencies.
- Runs `R CMD check` (examples, tests, and vignettes).
- Compiles C, C++, and Fortran source code.
- Grants full access to the filesystem, network, and environment.

### Privileged system modifications

revdeprun uses `sudo` across setup steps:

- Updates APT package lists and installs system packages.
- Installs R from downloaded `.deb` files.
- Executes shell commands from `pak::pkg_sysreqs()` output with `sudo`.
- Creates symlinks in `/usr/local/bin/` and `/opt/`.

### Supply chain dependencies

revdeprun downloads binaries and metadata from external services:

- R installers from `api.r-hub.io`.
- CRAN and Bioconductor packages from Posit Public Package Manager.
- Quarto releases from GitHub.

### Input processing risks

revdeprun accepts package inputs without sandboxing or validation:

- Clones Git URLs directly, which can trigger Git hooks.
- Extracts `.tar.gz` tarballs without path traversal checks.

## Disposable environments

**Never run revdeprun on local machines, production systems, or anywhere with sensitive data.**

### Recommended environments

Use one of the following isolated environments:

1. **Cloud VMs**: temporary cloud instances that you destroy after use.
2. **Containers**: ephemeral Docker or Podman containers with no mounted volumes.
3. **CI runners**: fresh GitHub Actions or GitLab CI runners that aren't self-hosted on shared infrastructure.

## Best practices

Follow these practices when running checks:

1. Limit blast radius by using isolated cloud accounts or projects with no
   access to other credentials.
2. Keep `revdeprun` updated to the latest stable release from crates.io:

   ```bash
   cargo install revdeprun
   ```

3. Verify inputs before running a check by confirming repository legitimacy and
   reviewing the reverse dependency list for unexpected packages.
4. Monitor checks while they run for unusual resource usage or network activity.

## Report vulnerabilities

### Vulnerabilities in revdeprun

**Don't open public issues for security vulnerabilities.** Report them privately
through [GitHub Security Advisories](https://github.com/nanxstats/revdeprun/security/advisories):

1. Open the repository's [Security Advisories page](https://github.com/nanxstats/revdeprun/security/advisories) and click **Report a vulnerability**.
2. Include a description, reproduction steps, affected versions, and impact.

You can expect an initial response within 48 hours.

### Malicious packages found during checks

Report malicious CRAN packages to the CRAN QA team at
[CRAN@R-project.org](mailto:CRAN@R-project.org).

## Version support

Only the latest stable release from crates.io receives security updates. Check
your installed version with `revdeprun --version`, and update with
`cargo install revdeprun`.
