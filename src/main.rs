use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::PathBuf,
    process::Command,
};

#[derive(Parser)]
#[command(
    name = "git-user",
    version,
    about = "Manage named Git commit identities"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add or overwrite a named identity
    Add {
        alias: String,

        #[arg(short, long)]
        name: String,

        #[arg(short, long)]
        email: String,
    },

    /// List saved identities and show the active global Git identity
    List,

    /// Show one saved identity
    Show { alias: String },

    /// Apply an identity as the Git user.name and user.email
    Use {
        alias: String,

        /// Apply to the current repository only instead of globally
        #[arg(short, long)]
        local: bool,
    },

    /// Interactively change an identity
    Edit { alias: String },

    /// Delete a saved identity
    Delete {
        alias: String,

        #[arg(short, long)]
        force: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Identity {
    name: String,
    email: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Store {
    identities: BTreeMap<String, Identity>,
}

fn config_path() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("dev", "sascha", "git-user")
        .context("Could not determine a platform config directory")?;

    Ok(dirs.config_dir().join("identities.json"))
}

fn load_store() -> Result<Store> {
    let path = config_path()?;

    if !path.exists() {
        return Ok(Store::default());
    }

    let content =
        fs::read_to_string(&path).with_context(|| format!("Could not read {}", path.display()))?;

    serde_json::from_str(&content).with_context(|| format!("Invalid JSON in {}", path.display()))
}

fn save_store(store: &Store) -> Result<()> {
    let path = config_path()?;
    let parent = path
        .parent()
        .context("Config path has no parent directory")?;

    fs::create_dir_all(parent).with_context(|| format!("Could not create {}", parent.display()))?;

    let json = serde_json::to_string_pretty(store)?;
    fs::write(&path, format!("{json}\n"))
        .with_context(|| format!("Could not write {}", path.display()))
}

#[derive(Debug, Clone, Copy)]
enum Scope {
    Global,
    Local,
}

impl Scope {
    fn flag(self) -> &'static str {
        match self {
            Scope::Global => "--global",
            Scope::Local => "--local",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Scope::Global => "global",
            Scope::Local => "local",
        }
    }
}

fn git_config_get(scope: Scope, key: &str) -> Option<String> {
    let output = Command::new("git")
        .args(["config", scope.flag(), "--get", key])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let value = String::from_utf8(output.stdout).ok()?;
    let value = value.trim().to_owned();

    (!value.is_empty()).then_some(value)
}

fn git_config_set(scope: Scope, key: &str, value: &str) -> Result<()> {
    let status = Command::new("git")
        .args(["config", scope.flag(), key, value])
        .status()
        .with_context(|| "Could not start Git. Is it installed and available in PATH?")?;

    if !status.success() {
        bail!("Git could not set {key}");
    }

    Ok(())
}

/// Fail early with a clear message instead of letting `git config --local` complain.
fn ensure_inside_repository() -> Result<()> {
    let output = Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .output()
        .with_context(|| "Could not start Git. Is it installed and available in PATH?")?;

    if !output.status.success() {
        bail!("Not inside a Git repository. Run without --local to set the global identity.");
    }

    Ok(())
}

fn read_value(label: &str, current: &str) -> Result<String> {
    print!("{label} [{current}]: ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let value = input.trim();
    Ok(if value.is_empty() {
        current.to_owned()
    } else {
        value.to_owned()
    })
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut store = load_store()?;

    match cli.command {
        Commands::Add { alias, name, email } => {
            store
                .identities
                .insert(alias.clone(), Identity { name, email });
            save_store(&store)?;
            println!("Saved identity '{alias}'.");
        }

        Commands::List => {
            let active_name =
                git_config_get(Scope::Global, "user.name").unwrap_or_else(|| "<not set>".into());
            let active_email =
                git_config_get(Scope::Global, "user.email").unwrap_or_else(|| "<not set>".into());

            println!("Active global Git identity:");
            println!("  {active_name} <{active_email}>");

            if store.identities.is_empty() {
                println!("\nNo saved identities yet.");
            } else {
                println!("\nSaved identities:");
                for (alias, identity) in &store.identities {
                    println!("  {alias:<16} {} <{}>", identity.name, identity.email);
                }
            }
        }

        Commands::Show { alias } => {
            let identity = store
                .identities
                .get(&alias)
                .with_context(|| format!("Unknown identity '{alias}'"))?;

            println!("Alias: {alias}");
            println!("Name:  {}", identity.name);
            println!("Email: {}", identity.email);
        }

        Commands::Use { alias, local } => {
            let identity = store
                .identities
                .get(&alias)
                .with_context(|| format!("Unknown identity '{alias}'"))?;

            let scope = if local { Scope::Local } else { Scope::Global };

            if local {
                ensure_inside_repository()?;
            }

            git_config_set(scope, "user.name", &identity.name)?;
            git_config_set(scope, "user.email", &identity.email)?;

            println!(
                "Now using '{alias}' ({}): {} <{}>",
                scope.label(),
                identity.name,
                identity.email
            );
        }

        Commands::Edit { alias } => {
            let identity = store
                .identities
                .get_mut(&alias)
                .with_context(|| format!("Unknown identity '{alias}'"))?;

            identity.name = read_value("Name", &identity.name)?;
            identity.email = read_value("Email", &identity.email)?;

            save_store(&store)?;
            println!("Updated identity '{alias}'.");
        }

        Commands::Delete { alias, force } => {
            let identity = store
                .identities
                .get(&alias)
                .with_context(|| format!("Unknown identity '{alias}'"))?
                .clone();

            if !force {
                print!(
                    "Delete '{alias}' ({} <{}>)? [y/N]: ",
                    identity.name, identity.email
                );
                io::stdout().flush()?;

                let mut answer = String::new();
                io::stdin().read_line(&mut answer)?;

                if !matches!(answer.trim().to_lowercase().as_str(), "y" | "yes") {
                    println!("Cancelled.");
                    return Ok(());
                }
            }

            store.identities.remove(&alias);
            save_store(&store)?;
            println!("Deleted identity '{alias}'.");
        }
    }

    Ok(())
}
