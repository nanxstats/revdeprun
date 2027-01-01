---
icon: lucide/refresh-ccw
---

# Dependencies

Dependency installation accounts for most setup time and failure modes in a
large reverse dependency check. revdeprun installs the needed packages once
into an isolated library (`revdep/library/`), prefers precompiled binaries when
available, and continues when individual packages are missing or fail to build.

This logic lives in the R scripts under `assets/r/` (`revdep-prelude.R`,
`revdep-install.R`, and `revdep-run.R`), which `src/revdep.rs` embeds at
compile time and assembles behind a generated configuration block. For details
on how scripts are assembled, see [Script assembly](workflow.md#script-assembly).

## Binary repositories

On Ubuntu, revdeprun configures three package repositories:

- CRAN binaries from Posit Public Package Manager (P3M), keyed by Ubuntu
  codename.
- CRAN source packages and metadata from P3M `cran/latest`.
- Bioconductor packages from P3M.

Using P3M binaries speeds up installation while reading metadata from
`cran/latest` keeps dependency resolution accurate.

## Dependency set

Computing the full recursive closure of `Suggests` across a large reverse
dependency list pulls in most of CRAN. To keep the library bounded while
giving `R CMD check` the packages it needs for examples, tests, and vignettes,
revdeprun installs the following targets:

- Your package and its dependencies from both CRAN metadata and your local
  `DESCRIPTION` file.
- All reverse dependencies of your package across `Depends`, `Imports`,
  `LinkingTo`, and `Suggests`.
- The recursive hard dependencies (`Depends`, `Imports`, and `LinkingTo`) of
  those reverse dependencies, plus their direct `Suggests` dependencies
  (excluding recursive `Suggests`).

## Failure handling and rate limits

To keep large installations from failing on transient errors or broken
packages, `revdep-install.R` applies the following measures:

- Passes pak's `?ignore-build-errors&ignore-unavailable` parameters for both
  direct targets and transitive dependencies (`*=?ignore-build-errors&ignore-unavailable`)
  and sets `pkg.include_linkingto = TRUE`, so packages served as source by P3M
  can build against their `LinkingTo` headers and one failing package doesn't
  stop the entire run.
- Retries `pak::pkg_install()` failures (up to 5 attempts) to recover from
  transient network errors.
- Installs into `revdep/library/` by setting `R_LIBS_USER` and `.libPaths()`.
- Shares a P3M request budget across pak's binary downloads and xfun's source
  tarball downloads. Large download sets run in batches of at most 1,800 P3M
  packages with a 5-minute cooldown between full batches to stay under P3M's
  approximate
  [2,000 request per 5 minutes rate limit](https://forum.posit.co/t/210701).
