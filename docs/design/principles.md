---
icon: lucide/lightbulb
---

# Principles

revdeprun wraps R installation, dependency setup, and `xfun::rev_check()` into
one workflow built for Ubuntu cloud instances.

## Design decisions

The implementation follows six constraints:

- Target disposable Ubuntu instances with internet access and no secrets.
- Provide defaults that work without manual tuning.
- Install binary packages whenever available to avoid compiling from source.
- Parallelize across all available CPU cores by default for both installs and
  checks.
- Expect network failures by retrying package installs and continuing past
  unavailable or broken packages.
- Keep the CLI small by exposing only the flags needed for the package input, R
  version, worker count, and workspace.

## Separate setup from checking

Most setup time and failure modes in a large reverse dependency check happen
before `xfun::rev_check()` starts: installing R, system libraries, and
thousands of R dependencies. Once that environment is ready,
`xfun::rev_check()` scales across all available CPU cores.

Because of this split, revdeprun runs in two phases; see
[Workflow](workflow.md).
