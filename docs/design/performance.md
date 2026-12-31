---
icon: lucide/circle-gauge
---

# Performance

revdeprun aims to minimize total runtime from a fresh instance to completed
check results. Setup time depends mostly on network throughput, disk I/O, and
metadata work on one core, whereas checking runs in parallel and scales with
additional and faster CPU cores.

## Hardware and OS limits

Keep the following machine limits in mind when sizing a cloud instance:

- On instances with many CPU cores, raise the open file descriptor limit with
  `ulimit -n 10240`.
- Expect diminishing returns from adding cores because the slowest individual
  packages determine the tail runtime of both installation and checks.
- Provision fast storage with adequate free space, since `R CMD check` writes
  many temporary files and logs.

## Parallel check workers

The `--num-workers` flag sets how many parallel workers `xfun::rev_check()`
uses. By default, revdeprun uses all available CPU cores.

## Binary package downloads

revdeprun sets pak and pkgcache async HTTP connection limits to speed up binary
package downloads from P3M. Downloads use the `Rscript` `--max-connections`
value (see [Connection limit tuning](#connection-limit-tuning)) for total
connections and raise the limit to 50 connections per host (up from pkgcache's
default of 6).

## Source tarball downloads

`xfun::rev_check()` downloads reverse dependency tarballs from CRAN and
supports parallel downloads starting in xfun 0.56
([yihui/xfun#112](https://github.com/yihui/xfun/pull/112)).

Concurrency is controlled by `getOption("xfun.rev_check.download_cores")`.
revdeprun sets this option to 50 instead of xfun's default of the CPU core
count.

## Connection limit tuning

revdeprun computes a `--max-connections` value for `Rscript` (available since
R 4.4.0) from `--num-workers`. When `xfun::rev_check()` runs many parallel
workers, the main R process opens pipes for interprocess communication and
other file connections during installs and checks, and can hit R's default
connection limit.

`util::optimal_max_connections` in `src/util.rs` computes the limit as:

```rust
max_connections = min(4096, ceil(max(128, 3 * Ncpus + 64) / 128) * 128)
```

Here `Ncpus` is the number of parallel workers revdeprun uses. This formula
accounts for four factors:

- The main process typically uses 1 to 2 R connections per worker for result
  and control pipes, plus fixed overhead.
- Multiplying by 3 leaves about 50% headroom above 2 connections per worker for
  extra connections opened by package code and parallel helpers.
- Adding 64 provides a fixed margin for the main process's own connections.
- Rounding up to a multiple of 128 keeps values between R's legacy default
  (`128`) and hard cap (`4096`).

The following limits apply for common core counts:

| CPU cores | Unrounded baseline | `--max-connections` |
|-----------|--------------------|---------------------|
| 16 | 112 | 128 (floor) |
| 32 | 160 | 256 |
| 128 | 448 | 512 |
| 256 | 832 | 896 |
| 384 | 1216 | 1280 |

## pkgdepends scheduler patch

pak embeds pkgdepends to plan and schedule package installations. With
thousands of packages, two bottlenecks appear:

- The worker pool can underfill when many small binary installs finish between
  polls, because pkgdepends starts only one task per event loop iteration.
- Updating remaining dependencies for every package in the plan becomes costly
  on large install graphs.

Before calling `pak::pkg_install()`, revdeprun applies
`assets/r/patch-pkgdepends.R` to refill all idle worker slots after each poll
and update `deps_left` only for packages whose builds are not yet complete.
