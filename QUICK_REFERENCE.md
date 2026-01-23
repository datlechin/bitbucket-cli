# Bitbucket CLI - Quick Reference Card

A handy cheat sheet for the most common `bb` commands.

---

## Authentication

```bash
# Browser login (OAuth)
bb auth login --with-web

# API token login
bb auth login --with-api-token

# Check auth status
bb auth status

# Refresh OAuth token
bb auth refresh

# Logout
bb auth logout

# Interactive setup
bb auth setup
```

---

## Repositories

```bash
# List repos
bb repo list
bb repo list -W myworkspace

# View repo
bb repo view myrepo

# Create repo
bb repo create myrepo --private
bb repo create myrepo --description "My project"

# Clone repo
bb repo clone myrepo
bb repo clone myrepo --ssh

# Fork repo
bb repo fork owner/repo

# Delete repo
bb repo delete myrepo
```

---

## Pull Requests

```bash
# List PRs
bb pr list
bb pr list --state OPEN
bb pr list --author username

# View PR
bb pr view 123
bb pr view 123 --with-comments

# Create PR
bb pr create
bb pr create --title "Fix bug" --description "..."

# Merge PR
bb pr merge 123
bb pr merge 123 --strategy squash

# Approve/Decline
bb pr approve 123
bb pr decline 123

# Comment
bb pr comment 123 --body "LGTM!"

# Diff
bb pr diff 123
```

---

## Issues

```bash
# List issues
bb issue list
bb issue list --state open
bb issue list --assignee @me

# View issue
bb issue view 42

# Create issue
bb issue create
bb issue create --title "Bug: ..." --priority critical

# Update issue
bb issue update 42 --state resolved
bb issue update 42 --assignee username

# Comment
bb issue comment 42 --body "Thanks!"

# Close/Reopen
bb issue close 42
bb issue reopen 42
```

---

## Pipelines

```bash
# List pipelines
bb pipeline list
bb pipeline list --branch main
bb pipeline list --status FAILED

# View pipeline
bb pipeline view {uuid}
bb pipeline view {uuid} --with-logs

# Trigger pipeline
bb pipeline run --branch main
bb pipeline run --branch main --variable KEY=VALUE

# Stop pipeline
bb pipeline stop {uuid}
```

---

## Branches

```bash
# List branches
bb branch list
bb branch list --name feature

# Create branch
bb branch create feature-x --from main

# Delete branch
bb branch delete feature-x
```

---

## Commits

```bash
# List commits
bb commit list
bb commit list --branch main
bb commit list --author username

# View commit
bb commit view abc123
bb commit view abc123 --with-diff
```

---

## Workspaces & Projects

```bash
# List workspaces
bb workspace list

# View workspace
bb workspace view myworkspace

# List projects
bb project list -W myworkspace

# View project
bb project view PROJ -W myworkspace
```

---

## Webhooks

```bash
# List webhooks
bb webhook list -R myrepo

# Create webhook
bb webhook create -R myrepo \
  --url https://example.com/hook \
  --events repo:push

# Delete webhook
bb webhook delete {uuid} -R myrepo
```

---

## Configuration

```bash
# Show config
bb config show

# Set values
bb config set default_workspace myworkspace
bb config set default_repository myrepo
bb config set output_format json
bb config set oauth_client_id YOUR_ID
bb config set oauth_client_secret YOUR_SECRET

# Get value
bb config get default_workspace

# Reset config
bb config reset

# Config file path
bb config path
```

---

## Output Formats

```bash
# Table (default)
bb repo list

# JSON
bb repo list -o json

# Pretty JSON
bb repo list -o json-pretty

# YAML
bb repo list -o yaml

# TSV
bb repo list -o tsv

# CSV
bb repo list -o csv

# Quiet (IDs only)
bb repo list -o quiet
```

---

## Global Options

```bash
# Output format
bb <command> -o json

# Disable colors
bb <command> --no-color

# Verbose output
bb <command> -v
bb <command> -vv

# Quiet mode
bb <command> -q

# Specify workspace
bb <command> -W myworkspace

# Specify repository
bb <command> -R myrepo
```

---

## Environment Variables

```bash
# Authentication
export BITBUCKET_EMAIL="your@email.com"
export BITBUCKET_API_TOKEN="token"
export BITBUCKET_ACCESS_TOKEN="oauth-token"
export BITBUCKET_REFRESH_TOKEN="refresh-token"

# OAuth Setup
export BITBUCKET_CLI_OAUTH_CLIENT_ID="client-id"
export BITBUCKET_CLI_OAUTH_CLIENT_SECRET="client-secret"

# Context
export BITBUCKET_WORKSPACE="myworkspace"
export BITBUCKET_REPO="myrepo"
```

---

## Common Workflows

### Daily Standup

```bash
bb pr list --state OPEN
bb issue list --assignee @me
bb pipeline list --limit 5
```

### Create Feature

```bash
git checkout -b feature-xyz
# ... make changes ...
git push origin feature-xyz
bb pr create --title "Add feature XYZ"
```

### Review & Merge

```bash
bb pr list
bb pr view 123
bb pr diff 123
bb pr approve 123
bb pr merge 123
```

### Bug Reporting

```bash
bb issue create \
  --title "Bug: App crashes" \
  --description "Steps to reproduce..." \
  --priority critical \
  --kind bug
```

### CI/CD Monitoring

```bash
bb pipeline list --branch main
bb pipeline view {uuid} --with-logs
```

---

## Scripting with jq

```bash
# Extract PR titles
bb pr list -o json | jq -r '.values[].title'

# Get failed pipelines
bb pipeline list -o json | \
  jq -r '.values[] | select(.state.result.name=="FAILED") | .uuid'

# List SSH clone URLs
bb repo list -o json | \
  jq -r '.values[] | .links.clone[] | select(.name=="ssh") | .href'

# Count open issues
bb issue list --state open -o json | jq '.size'
```

---

## Help

```bash
# General help
bb --help

# Command help
bb auth --help
bb repo --help
bb pr --help

# Subcommand help
bb pr create --help
bb repo create --help
```

---

## Tips & Tricks

1. **Auto-complete**: Add shell completion:
   ```bash
   # Bash
   bb completion bash > /etc/bash_completion.d/bb
   
   # Zsh
   bb completion zsh > ~/.zfunc/_bb
   ```

2. **Aliases in config**:
   ```toml
   [aliases]
   prs = "pr list --state OPEN"
   repos = "repo list"
   issues = "issue list --assignee @me"
   ```

3. **Use in scripts**:
   ```bash
   #!/bin/bash
   export BITBUCKET_EMAIL="ci@example.com"
   export BITBUCKET_API_TOKEN="$CI_TOKEN"
   
   # Get repo info as JSON
   bb repo view myrepo -o json > repo.json
   ```

4. **Watch pipelines**:
   ```bash
   watch -n 5 'bb pipeline list --branch main --limit 1'
   ```

---

## Troubleshooting

```bash
# Verbose mode for debugging
bb -vv <command>

# Check auth status
bb auth status

# Refresh expired OAuth token
bb auth refresh

# Re-authenticate
bb auth logout
bb auth login --with-web

# View config
bb config show

# Reset config
bb config reset
```

---

## Links

- [Full Documentation](README.md)
- [OAuth Setup](OAUTH_SETUP.md)
- [Contributing](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

---

**Print this page and keep it handy! 📄**
