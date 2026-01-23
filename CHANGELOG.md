# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Browser-based OAuth 2.0 authentication (Authorization Code Grant flow)
- Multiple authentication methods (OAuth, API tokens, repository tokens, workspace tokens)
- Secure credential storage in OS keychain
- Comprehensive repository management commands
- Pull request operations (list, view, create, merge, approve, comment)
- Issue tracking (create, update, close, comment)
- Pipeline monitoring and triggering
- Branch and commit operations
- Workspace and project management
- Webhook management
- File/source browsing
- Raw API access for advanced users
- Multiple output formats (table, JSON, YAML, TSV, CSV)
- Auto-detection of workspace/repo from git remote
- Interactive setup wizard
- Token refresh capability for OAuth
- Configuration management
- Colorful terminal output

### Changed
- N/A (initial release)

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- OAuth redirect_uri parameter now correctly included in token exchange requests
- Proper error messages when OAuth credentials are not configured

### Security
- Credentials stored securely in OS keychain
- OAuth state parameter for CSRF protection
- Support for refresh tokens to minimize re-authentication

## [0.1.0] - 2024-01-XX (Planned First Release)

### Added
- Initial release of Bitbucket CLI
- Core authentication system
- Basic repository commands
- Pull request management
- Issue tracking
- Pipeline operations
- Configuration system
- Documentation (README, OAUTH_SETUP, CONTRIBUTING)

---

## Release Notes

### Version 0.1.0 - Initial Release

**Highlights:**

🎉 **Welcome to Bitbucket CLI!** A comprehensive command-line interface for Bitbucket Cloud, inspired by GitHub CLI.

**Key Features:**

✨ **Authentication**
- Browser-based OAuth login (like `gh auth login`)
- API token authentication
- Multiple token types supported
- Secure keychain storage

⚡ **Repository Management**
- List, view, create, clone, fork repositories
- Full repository lifecycle management
- Git remote auto-detection

🔀 **Pull Requests**
- Create, merge, approve, decline PRs
- View diffs and comments
- Manage reviewers

🐛 **Issue Tracking**
- Create, update, close issues
- Comment and assign issues
- Filter by state, assignee, reporter

🚀 **CI/CD**
- Monitor pipeline status
- Trigger builds
- View logs

📊 **Output Options**
- Beautiful tables
- JSON for scripting
- YAML, TSV, CSV formats
- AI-agent optimized

**Getting Started:**

```bash
# Install
cargo install bitbucket-cli

# Authenticate
bb auth login --with-web

# Start using!
bb repo list
bb pr list
bb pipeline list
```

For full documentation, see [README.md](README.md)

---

## How to Read This Changelog

### Types of Changes

- **Added**: New features
- **Changed**: Changes in existing functionality
- **Deprecated**: Soon-to-be removed features
- **Removed**: Now removed features
- **Fixed**: Bug fixes
- **Security**: Vulnerability fixes

### Version Format

- **MAJOR.MINOR.PATCH** (e.g., 1.2.3)
- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes

---

## Upgrade Guide

### From Future Versions

Upgrade guides will be provided here when applicable.

---

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to contribute to this project.

---

[Unreleased]: https://github.com/your-org/bitbucket-cli/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/your-org/bitbucket-cli/releases/tag/v0.1.0
