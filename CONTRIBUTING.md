# Contributing to Bitbucket CLI

Thank you for your interest in contributing to Bitbucket CLI! This document provides guidelines and instructions for contributing.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Project Structure](#project-structure)
- [How to Contribute](#how-to-contribute)
- [Coding Standards](#coding-standards)
- [Testing](#testing)
- [Pull Request Process](#pull-request-process)
- [Issue Guidelines](#issue-guidelines)

---

## Code of Conduct

This project adheres to a code of conduct that we expect all contributors to follow:

- Be respectful and inclusive
- Welcome newcomers and help them get started
- Focus on what's best for the community
- Show empathy towards other community members

---

## Getting Started

### Prerequisites

- **Rust** 1.70 or higher ([install](https://rustup.rs/))
- **Git**
- **Bitbucket account** (for testing)

### Fork and Clone

```bash
# Fork the repository on GitHub
# Then clone your fork
git clone https://github.com/YOUR-USERNAME/bitbucket-cli.git
cd bitbucket-cli

# Add upstream remote
git remote add upstream https://github.com/your-org/bitbucket-cli.git
```

---

## Development Setup

### Build the Project

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run the CLI
cargo run -- --help
```

### Run Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output
cargo test -- --nocapture
```

### Check Code Quality

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Lint code
cargo clippy

# Fix clippy warnings
cargo clippy --fix
```

---

## Project Structure

```
bitbucket-cli/
├── src/
│   ├── api/              # API client and OAuth implementation
│   │   ├── client.rs     # Main Bitbucket API client
│   │   ├── oauth.rs      # OAuth 2.0 flows
│   │   ├── endpoints.rs  # API endpoint constants
│   │   └── error.rs      # Error types
│   ├── commands/         # CLI command implementations
│   │   ├── auth.rs       # Authentication commands
│   │   ├── repo.rs       # Repository commands
│   │   ├── pr.rs         # Pull request commands
│   │   ├── issue.rs      # Issue commands
│   │   ├── pipeline.rs   # Pipeline commands
│   │   └── ...
│   ├── config/           # Configuration and credentials
│   │   ├── auth.rs       # Credential management
│   │   ├── settings.rs   # App configuration
│   │   └── mod.rs
│   ├── models/           # Data models (API responses)
│   │   ├── repository.rs
│   │   ├── pullrequest.rs
│   │   ├── user.rs
│   │   └── ...
│   ├── output/           # Output formatting
│   │   └── printer.rs    # Table, JSON, YAML formatters
│   ├── main.rs           # Application entry point
│   └── lib.rs            # Library exports
├── Cargo.toml            # Dependencies and metadata
├── README.md             # Main documentation
├── OAUTH_SETUP.md        # OAuth setup guide
├── CONTRIBUTING.md       # This file
└── LICENSE               # MIT license
```

---

## How to Contribute

### Types of Contributions

We welcome various types of contributions:

1. **Bug Fixes** - Fix issues and bugs
2. **New Features** - Add new commands or functionality
3. **Documentation** - Improve docs, guides, examples
4. **Tests** - Add or improve test coverage
5. **Performance** - Optimize code performance
6. **Refactoring** - Improve code quality

### Contribution Workflow

1. **Find or create an issue**
   - Check existing issues
   - Create a new issue if needed
   - Discuss your approach

2. **Create a feature branch**
   ```bash
   git checkout -b feature/your-feature-name
   # or
   git checkout -b fix/your-bug-fix
   ```

3. **Make your changes**
   - Write code
   - Add tests
   - Update documentation

4. **Test your changes**
   ```bash
   cargo test
   cargo clippy
   cargo fmt
   ```

5. **Commit your changes**
   ```bash
   git add .
   git commit -m "feat: add new feature"
   # or
   git commit -m "fix: resolve issue #123"
   ```

6. **Push to your fork**
   ```bash
   git push origin feature/your-feature-name
   ```

7. **Create a Pull Request**
   - Go to GitHub
   - Click "New Pull Request"
   - Fill in the PR template
   - Wait for review

---

## Coding Standards

### Rust Style Guide

Follow the official [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/):

- Use `cargo fmt` for automatic formatting
- Use `cargo clippy` for linting
- Write idiomatic Rust code
- Add documentation comments for public APIs

### Code Organization

```rust
// Good: Organized imports
use anyhow::{Context, Result};
use clap::Subcommand;
use serde::{Deserialize, Serialize};

use crate::api::BitbucketClient;
use crate::config::Config;

// Good: Clear function signatures with docs
/// Lists all repositories in the workspace
///
/// # Arguments
/// * `client` - Authenticated Bitbucket client
/// * `workspace` - Workspace slug
///
/// # Returns
/// List of repositories
pub async fn list_repositories(
    client: &BitbucketClient,
    workspace: &str,
) -> Result<Vec<Repository>> {
    // Implementation
}
```

### Error Handling

```rust
// Good: Use Result and context
pub async fn get_repository(&self, name: &str) -> Result<Repository> {
    self.client
        .get(&format!("/repositories/{}/{}", self.workspace, name))
        .send()
        .await
        .context("Failed to fetch repository")?
        .json()
        .await
        .context("Failed to parse repository")
}

// Bad: Unwrap or panic
let repo = response.json().unwrap(); // Don't do this
```

### Naming Conventions

- **Functions**: `snake_case`
- **Types/Structs**: `PascalCase`
- **Constants**: `SCREAMING_SNAKE_CASE`
- **Modules**: `snake_case`

---

## Testing

### Writing Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_repository_url() {
        let url = "https://bitbucket.org/workspace/repo.git";
        let (workspace, repo) = parse_url(url).unwrap();
        assert_eq!(workspace, "workspace");
        assert_eq!(repo, "repo");
    }

    #[tokio::test]
    async fn test_api_client() {
        // Async test
        let client = create_test_client();
        let result = client.get_user().await;
        assert!(result.is_ok());
    }
}
```

### Running Tests

```bash
# All tests
cargo test

# Specific module
cargo test api::

# Integration tests
cargo test --test integration

# With output
cargo test -- --nocapture --test-threads=1
```

### Test Coverage

We aim for:
- **Unit tests**: Core logic and utilities
- **Integration tests**: API interactions
- **E2E tests**: CLI commands

---

## Pull Request Process

### Before Submitting

- [ ] Code compiles without warnings
- [ ] All tests pass
- [ ] Code is formatted (`cargo fmt`)
- [ ] No clippy warnings (`cargo clippy`)
- [ ] Documentation is updated
- [ ] CHANGELOG.md is updated (if applicable)

### PR Template

```markdown
## Description
Brief description of the changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

## Testing
How did you test your changes?

## Checklist
- [ ] Tests pass
- [ ] Code is formatted
- [ ] Documentation updated
- [ ] No clippy warnings

## Related Issues
Closes #123
```

### Review Process

1. **Automated checks** run (CI/CD)
2. **Code review** by maintainers
3. **Feedback** and discussion
4. **Approval** and merge

---

## Issue Guidelines

### Creating Issues

#### Bug Report Template

```markdown
**Description**
Clear description of the bug

**Steps to Reproduce**
1. Run command: `bb repo list`
2. See error: ...

**Expected Behavior**
What should happen

**Actual Behavior**
What actually happens

**Environment**
- OS: macOS 13.0
- Rust version: 1.75
- CLI version: 0.1.0

**Additional Context**
Any other relevant information
```

#### Feature Request Template

```markdown
**Problem**
What problem does this solve?

**Proposed Solution**
How should it work?

**Alternatives**
Other approaches considered

**Additional Context**
Examples, mockups, etc.
```

### Issue Labels

- `bug` - Something isn't working
- `enhancement` - New feature or request
- `documentation` - Documentation improvements
- `good first issue` - Good for newcomers
- `help wanted` - Extra attention needed
- `question` - Further information requested

---

## Development Tips

### Debugging

```bash
# Run with verbose logging
RUST_LOG=debug cargo run -- repo list

# Run specific command
cargo run -- auth login --with-web

# Profile performance
cargo build --release
time ./target/release/bb repo list
```

### Working with the API

```rust
// Test API endpoints manually
let client = BitbucketClient::new(url, creds)?;
let response = client
    .http_client
    .get("https://api.bitbucket.org/2.0/user")
    .send()
    .await?;
println!("{:?}", response.json::<serde_json::Value>().await?);
```

### Adding New Commands

1. Create new file in `src/commands/`
2. Define command structure with `clap`
3. Implement command logic
4. Add to `src/commands/mod.rs`
5. Update `src/main.rs`
6. Add tests
7. Update documentation

Example:

```rust
// src/commands/mycommand.rs
use anyhow::Result;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum MyCommands {
    /// Do something
    DoSomething {
        #[arg(short, long)]
        option: String,
    },
}

pub async fn execute(cmd: MyCommands, ctx: Context) -> Result<()> {
    match cmd {
        MyCommands::DoSomething { option } => {
            // Implementation
            Ok(())
        }
    }
}
```

---

## Release Process

### Version Numbering

We follow [Semantic Versioning](https://semver.org/):

- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes

### Creating a Release

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Commit: `git commit -m "chore: release v0.2.0"`
4. Tag: `git tag v0.2.0`
5. Push: `git push origin main --tags`
6. GitHub Actions builds and publishes

---

## Communication

### Channels

- **GitHub Issues**: Bug reports, feature requests
- **GitHub Discussions**: Questions, ideas, show & tell
- **Pull Requests**: Code reviews, suggestions

### Response Times

- Issues: 1-3 days
- Pull Requests: 2-5 days
- Security issues: 24 hours

---

## Resources

### Helpful Links

- [Rust Book](https://doc.rust-lang.org/book/)
- [Clap Documentation](https://docs.rs/clap/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [Bitbucket Cloud API](https://developer.atlassian.com/cloud/bitbucket/rest/)

### Examples to Study

- [GitHub CLI (gh)](https://github.com/cli/cli)
- [GitLab CLI (glab)](https://gitlab.com/gitlab-org/cli)
- [Cargo](https://github.com/rust-lang/cargo)

---

## Recognition

Contributors are recognized in:
- `CONTRIBUTORS.md` file
- Release notes
- GitHub contributor graph

---

## Questions?

If you have questions:

1. Check the [README](README.md)
2. Search existing [issues](https://github.com/your-org/bitbucket-cli/issues)
3. Ask in [Discussions](https://github.com/your-org/bitbucket-cli/discussions)
4. Create a new issue

---

**Thank you for contributing to Bitbucket CLI! 🎉**
