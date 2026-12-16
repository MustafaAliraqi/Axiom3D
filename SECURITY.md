# Security Policy

Axiom3D is an early-stage alpha project. It is not yet a security-hardened
production environment, and external adapters or model endpoints must be treated
as untrusted integrations.

## Supported versions

Security fixes are applied to the latest development state on `main`. Older
commits and prerelease tags may not receive fixes.

## Reporting a vulnerability

Please report suspected vulnerabilities privately through the repository's
GitHub **Security** tab using **Report a vulnerability**. Do not publish an
exploit, credentials, API keys, private project files or personal data in a
public issue.

Include the affected commit or release, operating system, relevant adapter or
provider configuration (with secrets removed), reproduction steps and the
security impact you observed.

There is no guaranteed response-time SLA for this alpha project. Reports will
be reviewed as maintainer capacity permits. Please allow time for investigation
and a fix before public disclosure.

## Current trust boundaries

- Model output is untrusted and must only reach explicitly registered tools.
- The initial IDE agent tools are limited to preview-scene inspection and
  primitive add/move operations.
- Blender and Godot bridges expose bounded, allow-listed operations; they are
  not general-purpose script or shell execution interfaces.
- Provider credentials belong in the desktop process environment, not prompts,
  project files, browser storage or issue reports.
- External applications, project files and model endpoints may still contain
  vulnerabilities outside Axiom3D's control.
