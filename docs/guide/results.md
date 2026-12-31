---
icon: lucide/flag
---

# Results

`revdeprun` and `xfun::rev_check()` write all run artifacts under the target
package directory.

## Output files

After a check finishes, the package directory contains the following paths:

- `revdep/library/`: isolated R library containing preinstalled dependencies.
- `00check_diffs.md`: summary of packages whose check results changed.
- `00check_diffs.html`: HTML version of the summary.
- `*.Rcheck/` and `*.Rcheck2/`: `R CMD check` output for each reverse
  dependency with check issues.

`xfun::rev_check()` controls this layout and omits summary files and check
directories when zero reverse dependency check issues occur.

## Interpret diff reports

`xfun::rev_check()` checks each reverse dependency twice: once against the CRAN
version of your package and once against your development version.

The diff report highlights regressions likely caused by your changes rather
than unrelated breakage on CRAN. False positives can still occur, so review
each reported change before acting on it; false negatives are much less likely.

## Transfer results

Cloud instances are often billed by the minute, so you want check results off
the machine as soon as a run finishes. `revdeprun bundle` packs the review
files listed in [Output files](#output-files) into a single `.tar.zst` archive,
excluding package sources, `revdep/library/`, and downloaded `tarball/` sources:

```bash
revdeprun bundle ggsci
```

`revdeprun bundle` writes the archive next to the package directory as
`<package>-revdep.tar.zst` and prints `scp` and `tar` commands to paste on your
local machine:

```bash
scp ubuntu@HOST:/home/ubuntu/ggsci-revdep.tar.zst .
tar -xf ggsci-revdep.tar.zst
```

`revdeprun` prints the summary and transfer commands to stderr, including in
noninteractive SSH sessions and when stderr is redirected to a log file. Pass
`--output` to choose a different filename or directory outside the `*.Rcheck/`
and `*.Rcheck2/` directories. The command rejects output paths inside those
directories (including paths reached through symlinks).

`revdeprun` fills in the username, absolute path, and instance address when the
SSH session exposes a public IP; otherwise replace `HOST` with the address you
connect to. Extracting the archive creates a single directory named after the
bundle file (for example, `ggsci-revdep/`) containing the review files.

Both GNU `tar` (1.31 or later) and macOS `tar` extract `.tar.zst` archives
using the `zstd` command. If extraction fails, install `zstd`:

```bash
brew install zstd              # macOS
sudo apt-get install -y zstd   # Ubuntu
```

If the check found no problems, `xfun::rev_check()` leaves no `*.Rcheck/`
directories or summary files, and `revdeprun bundle` exits with an error. The
summary printed at the end of a check tells you whether results are available
to bundle.
