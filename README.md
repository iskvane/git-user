# git-user

A small Rust CLI for managing multiple Git commit identities.

Save named identities such as `work` and `personal`, inspect them, edit them, and switch the active **global** Git `user.name` and `user.email` with one command. Git uses these values to label future commits. [web:6][web:11]

## Features

- Store multiple named Git identities locally
- List saved identities and the currently active global Git identity
- Add, show, edit, and delete identities
- Switch the global Git identity with a single command
- Switch the identity for the current repository only with `use --local`
- Confirmation prompt before deletion
- Cross-platform configuration storage

> By default `git-user` changes Git’s **global** configuration. Use `use --local` to write the identity into the current repository instead, which overrides the global identity there. [web:6][web:11]

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) with Cargo
- Git installed and available through your `PATH`

Check both installations:

```bash
rustc --version
cargo --version
git --version
```

## Installation

### From source

```bash
git clone https://github.com/<your-username>/git-user.git
cd git-user
cargo install --path .
```

After installation, verify that the command is available:

```bash
git-user --help
```

### Run without installing

From the project directory:

```bash
cargo run -- --help
```

## Quick start

Create identities for work and personal projects:

```bash
git-user add work --name "Iskander Vane" --email "iskander@mycompany.com"
git-user add personal --name "Iskander Vane" --email "iskander@ivane.dev"
```

List all saved identities and see the active global Git identity:

```bash
git-user list
```

Switch to the work identity:

```bash
git-user use work
```

This is equivalent to running:

```bash
git config --global user.name "Iskander Vane"
git config --global user.email "iskander@ivane.dev"
```

Global Git configuration applies to repositories that do not define a repository-local identity. [web:6][web:11]

## Commands

### Add an identity

```bash
git-user add <alias> --name "<name>" --email "<email>"
```

Example:

```bash
git-user add work --name "Iskander Vane" --email "iskander@mycompany.com"
```

If the alias already exists, it is overwritten.

### List identities

```bash
git-user list
```

Example output:

```text
Active global Git identity:
  Iskander Vane <iskander@ivane.dev>

Saved identities:
  personal         Iskander Vane <iskander@ivane.dev>
  work             Iskander Vane <iskander@mycompany.com>
```

### Show an identity

```bash
git-user show <alias>
```

Example:

```bash
git-user show work
```

Example output:

```text
Alias: work
Name:  Iskander Vane
Email: iskander@mycompany.com
```

### Use an identity

```bash
git-user use <alias> [--local]
```

Example:

```bash
git-user use personal
```

This updates the active global Git identity:

```text
Now using 'personal' (global): Iskander Vane <iskander@ivane.dev>
```

You can confirm the values directly through Git:

```bash
git config --global user.name
git config --global user.email
```

#### Only for the current repository

Pass `--local` (or `-l`) to write the identity into the current repository’s `.git/config` and leave the global configuration untouched:

```bash
cd ~/projects/company-service
git-user use work --local
```

```text
Now using 'work' (local): Iskander Vane <iskander@mycompany.com>
```

This is equivalent to running:

```bash
git config --local user.name "Iskander Vane"
git config --local user.email "iskander@mycompany.com"
```

The local identity wins over the global one in that repository. If you run `--local` outside a Git repository, the command fails without changing anything:

```text
Error: Not inside a Git repository. Run without --local to set the global identity.
```

### Edit an identity

```bash
git-user edit <alias>
```

Example:

```bash
git-user edit work
```

The command interactively asks for a new name and email. Press Enter to keep the existing value.

```text
Name [Iskander Vane]:
Email [iskander@ivane.dev]:
```

### Delete an identity

```bash
git-user delete <alias>
```

Example:

```bash
git-user delete personal
```

The command asks for confirmation before deleting the saved identity. To skip the prompt:

```bash
git-user delete personal --force
```

Deleting an alias does **not** change your currently active Git configuration.

## Configuration storage

`git-user` saves aliases in a separate JSON file. It does not directly manage Git’s configuration file; it invokes `git config --global` when you run `git-user use <alias>`.

The exact location depends on your operating system:

| Platform | Typical location |
| --- | --- |
| Windows | `%APPDATA%\user\git-user\config\identities.json` |
| Linux | `~/.config/git-user/identities.json` |
| macOS | `~/Library/Application Support/git-user/identities.json` |

The file has this format:

```json
{
  "identities": {
    "work": {
      "name": "Iskander Vane",
      "email": "iskander@company.com"
    },
    "personal": {
      "name": "Iskander Vane",
      "email": "iskander@ivane.dev"
    }
  }
}
```

Avoid committing this file to a repository, particularly if your identities contain company email addresses.

## Git scopes

Git supports multiple configuration scopes:

| Scope | Applies to | Priority |
| --- | --- | --- |
| System | Every user on the machine | Lowest |
| Global | Your user account | Middle |
| Local | The current repository | Highest |

This tool manages the **global** scope by default and the **local** scope with `git-user use <alias> --local`. A local `user.name` or `user.email` configured in `.git/config` wins over the global values. [web:6][web:11]

To inspect the effective identity in a repository, run:

```bash
git config user.name
git config user.email
```

To see all configured values and their origins:

```bash
git config --show-origin --list
```

## Development

Run the project locally:

```bash
cargo run -- list
```

Format the source code:

```bash
cargo fmt
```

Run Clippy:

```bash
cargo clippy -- -D warnings
```

Build a release binary:

```bash
cargo build --release
```

The compiled binary is written to:

```text
target/release/git-user
```

On Windows:

```text
target/release/git-user.exe
```

## Roadmap

- [x] `use --local <alias>` to set the identity for the current repository only
- [ ] Detect and display the effective repository identity
- [ ] Import existing Git identities
- [ ] Shell completions for Bash, Zsh, Fish, and PowerShell
- [ ] `default` command to select a preferred startup identity
- [ ] Configurable storage path

## License

This project is licensed under the [MIT License](LICENSE).
