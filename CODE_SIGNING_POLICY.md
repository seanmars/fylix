# Code Signing Policy

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/).

## Scope

This policy applies to official Windows release binaries of **Fylix** (`seanmars/fylix`) published
through GitHub Releases from tagged commits (`v*`, including Stable and Release Candidate channels):

- Portable executables: `fylix-<version>.exe` (x64) and `fylix-<version>-arm64.exe` (ARM64)
- Installers: `fylix-<version>-setup.exe` (x64) and `fylix-<version>-arm64-setup.exe` (ARM64)

All signed artifacts are built exclusively from this repository's public source code on
GitHub-hosted runners via [`.github/workflows/release.yml`](.github/workflows/release.yml), only
after the test suite passes. Nightly builds are not signed with the release certificate.

## Team roles

Fylix is currently a single-maintainer open-source project and does not accept external pull
requests (see [CONTRIBUTING.md](CONTRIBUTING.md)).

- **Authors / Committers**: [@seanmars](https://github.com/seanmars)
- **Reviewers**: [@seanmars](https://github.com/seanmars)
- **Approvers**: [@seanmars](https://github.com/seanmars)

Multi-factor authentication (MFA) is enforced on both GitHub and SignPath accounts for all team
roles. Release signing requests are approved only for official tagged builds produced by the
repository's release workflow.

## Privacy policy

This program will not transfer any information to other networked systems unless specifically
requested by the user or the person installing or operating it.

Specifically:

- **Zero telemetry**: Fylix collects no analytics, usage metrics, crash telemetry, or personal
  data.
- **Update checks**: Fylix optionally checks GitHub Releases for updates (configurable and can be
  disabled under **Settings › About**). Updates are downloaded and installed only when the user
  chooses to do so, and every downloaded update is cryptographically verified against Fylix's
  built-in minisign public key and SHA-256 checksum.
- **Custom update routes**: Users may optionally configure their own HTTPS mirror prefix or HTTP
  proxy under **Settings › About › Updates › Download route**. Fylix ships no built-in mirrors and
  only connects to a route explicitly configured by the user.
- **Remote locations**: Fylix connects to SMB, SFTP, or WebDAV servers only when explicitly opened
  by the user. SFTP host keys are verified against `%APPDATA%\Fylix\known_hosts`, and credentials
  are stored in Windows Credential Manager only when the user ticks **Remember**.

## System changes and uninstallation

Fylix makes no hidden system modifications. Optional features such as the NTFS search service and
"Open folders in Fylix" require explicit user action (and Windows UAC approval where elevated
privileges are needed), back up previous folder-handler registry values for restoration, and can be
completely removed via **Settings › About › Remove Fylix from this PC**, Windows **Settings ›
Apps**, or `fylix --uninstall`. See [SECURITY.md](SECURITY.md) for full details.
