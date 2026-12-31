---
icon: lucide/shield-check
---

# Security

Reverse dependency checks execute arbitrary R code from third-party packages,
download content from external services, and install system packages with
`sudo`.

!!! danger "Don't run revdeprun on a machine with secrets"
    Use a disposable cloud instance or container, assume the environment can be
    compromised, and destroy it when the run finishes.

## Threat model

Assume that any reverse dependency can perform the following actions:

- Read any file that your user account can read.
- Send any reachable data over the network.
- Abuse `sudo` if it can influence how you provision the environment.

revdeprun automates setup, but it doesn't sandbox or isolate the packages it
checks.

## Safe operating practices

- Use a dedicated, temporary cloud VM without persistent credentials.
- Use instance profiles or roles with minimal permissions, or none at all.
- Don't mount shared volumes.
- Don't run revdeprun on a laptop, workstation, or CI runner with production access.
- Treat generated output (such as HTML reports) as untrusted content.

For complete security guidelines, see
[SECURITY.md](https://github.com/nanxstats/revdeprun/blob/main/SECURITY.md).
