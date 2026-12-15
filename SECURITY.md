# Security Policy

## Supported Versions

Security fixes are applied to the latest release on the `main` branch.

| Version | Supported |
| :--- | :--- |
| Latest release / `main` | Yes |
| Older releases | No |

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub issues.**

Instead, please report them privately using [GitHub Private Vulnerability Reporting](https://github.com/jtdubs/fullstack/security/advisories/new).

When reporting an issue, please include:
- A clear description of the vulnerability and its potential impact
- Steps to reproduce or a minimal proof of concept
- Affected `fullstack` / `fscalc` version or commit hash, plus relevant environment details

### Scope

`fullstack` is strictly offline and makes no network requests. Areas of security interest include:
- **Expression evaluation & unit algebra (`fullstack-core`)**: Unbounded memory growth, panics, or denial of service from untrusted inputs (for example, piped into `fscalc`).
- **Configuration & session state parsing (`fullstack-gtk`)**: Malformed `config.kdl`, `style.css`, or `state.json` files causing unintended filesystem access or crashes.

## Disclosure Process

We aim to acknowledge security reports within 72 hours and will work with you to validate, fix, and coordinate disclosure once a patch is available.
