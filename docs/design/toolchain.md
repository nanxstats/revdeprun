---
icon: lucide/wrench
---

# Toolchain

revdeprun installs R and the document tools that `R CMD check` expects when
building vignettes and manuals.

## R version resolution

Unless you pass `--skip-r-install`, revdeprun resolves R versions through the
R-hub R versions API (see `src/r_version.rs`). It supports the shorthand
specifiers from `r-lib/actions/setup-r`:

- `release` (default)
- `devel`
- `oldrel-1`
- Explicit versions such as `4.3.3`

Debian is not officially supported. When the API doesn't recognize a newer
Debian release, revdeprun tries older Debian releases in order until the API
returns a compatible installer. Other API errors, such as an invalid R version
specifier, fail immediately.

## R setup on Ubuntu

On Ubuntu, revdeprun downloads the `.deb` installer for your platform, installs
system prerequisites, and installs the package with `gdebi` (see
`src/r_install.rs`). It then creates symlinks in `/usr/local/bin` so `R` and
`Rscript` are on `PATH`.

If R is already installed, pass `--skip-r-install` to reuse it. This flag
skips version resolution, R installation, and the document tools described in
[Document tools](#document-tools). `revdeprun` ignores `--r-version`, and `R`
and `Rscript` must already be on `PATH`.

## Document tools

Many CRAN packages build vignettes or PDF manuals during `R CMD check`. Unless
`--skip-r-install` is set, revdeprun installs the following tools when they are
missing:

- Quarto, resolved to the current stable release from Quarto's download
  metadata.
- pandoc, installed with `apt`.
- TinyTeX, installed with `quarto install tinytex`, along with symlinks in
  `/usr/local/bin` for `tlmgr`, `pdflatex`, `xelatex`, and `lualatex`.

This minimal setup prevents vignette and PDF manual checks from failing due to
missing executables.
