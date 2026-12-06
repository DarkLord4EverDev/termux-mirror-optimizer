mod mirror;
mod probe;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::env;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Parser)]
#[command(
    name = "tmo-mirrors",
    version,
    about = "Find a Termux package mirror that works well on your connection."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Show basic information about the current environment.
    Doctor,
    /// Discover and inspect the installed Termux mirror catalogue.
    Mirrors {
        #[command(subcommand)]
        command: MirrorCommands,
    },
    /// Check mirror availability with small HTTP requests.
    Check {
        /// Mirror group to check (for example: all, asia, europe).
        #[arg(long, default_value = "all")]
        group: String,
        /// Per-request timeout in seconds.
        #[arg(long, default_value_t = 4)]
        timeout: u64,
    },
}

#[derive(Debug, Subcommand)]
enum MirrorCommands {
    /// List mirrors from the local Termux mirror catalogue.
    List {
        /// Mirror group to list (for example: all, asia, europe).
        #[arg(long, default_value = "all")]
        group: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Doctor) => doctor(),
        Some(Commands::Mirrors {
            command: MirrorCommands::List { group },
        }) => list_mirrors(&group),
        Some(Commands::Check { group, timeout }) => check(&group, timeout),
        None => {
            println!("No command supplied. Run 'tmo-mirrors --help' to see available commands.");
            Ok(())
        }
    }
}

fn doctor() -> Result<()> {
    let prefix = env::var("PREFIX").ok();
    let in_termux = prefix.as_deref().is_some_and(is_termux_prefix);

    match in_termux {
        true => println!("Termux environment: detected"),
        false => println!("Termux environment: not detected"),
    }

    match prefix {
        Some(value) => println!("PREFIX: {value}"),
        None => println!("PREFIX: not set"),
    }

    Ok(())
}

fn list_mirrors(group: &str) -> Result<()> {
    let mirrors = discover_mirrors(group)?;
    if mirrors.is_empty() {
        println!("No mirrors found in group '{group}'.");
        return Ok(());
    }

    println!("{:<24} {:<18} URL", "MIRROR", "GROUP");
    for mirror in &mirrors {
        println!(
            "{:<24} {:<18} {}",
            truncate(&mirror.name, 24),
            truncate(&mirror.group, 18),
            mirror.main_url
        );
        if let Some(description) = &mirror.description {
            println!("  {description}");
        }
    }

    println!("\n{} mirror(s) found.", mirrors.len());
    Ok(())
}

fn check(group: &str, timeout: u64) -> Result<()> {
    if timeout == 0 {
        anyhow::bail!("timeout must be greater than zero");
    }

    let mirrors = discover_mirrors(group)?;
    if mirrors.is_empty() {
        anyhow::bail!("no mirrors found in group '{group}'");
    }

    println!(
        "Checking {} mirror(s) in group '{group}' ({}s timeout, one request at a time)...\n",
        mirrors.len(),
        timeout
    );

    let mut results = probe::check_mirrors(mirrors, Duration::from_secs(timeout));
    results.sort_by(|a, b| match (a.available, b.available) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.elapsed.cmp(&b.elapsed),
    });

    println!("{:<24} {:<12} {:>10}  URL", "MIRROR", "STATUS", "TIME");
    let mut available = 0;

    for result in &results {
        let status = if result.available {
            available += 1;
            format!("HTTP {}", result.status.unwrap_or_default())
        } else {
            result
                .status
                .map_or_else(|| "FAILED".to_string(), |status| format!("HTTP {status}"))
        };

        let elapsed = if result.elapsed.is_zero() {
            "-".to_string()
        } else {
            format!("{:.0} ms", result.elapsed.as_secs_f64() * 1000.0)
        };

        println!(
            "{:<24} {:<12} {:>10}  {}",
            truncate(&result.mirror.name, 24),
            status,
            elapsed,
            result.mirror.main_url
        );

        if let Some(error) = &result.error {
            println!("  {error}");
        }
    }

    println!(
        "\n{} of {} mirror(s) responded successfully.",
        available,
        results.len()
    );
    println!("This check measures response time, not download throughput.");
    Ok(())
}

fn discover_mirrors(group: &str) -> Result<Vec<mirror::Mirror>> {
    let prefix = env::var_os("PREFIX")
        .map(PathBuf::from)
        .context("PREFIX is not set; run this command inside Termux")?;

    mirror::discover(&prefix, group)
        .with_context(|| format!("could not read the Termux mirror catalogue for group '{group}'"))
}

fn truncate(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();
    let shortened: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!(
            "{}…",
            shortened
                .chars()
                .take(max_chars.saturating_sub(1))
                .collect::<String>()
        )
    } else {
        shortened
    }
}

fn is_termux_prefix(prefix: &str) -> bool {
    prefix.ends_with("/com.termux/files/usr")
}

#[cfg(test)]
mod tests {
    use super::{is_termux_prefix, truncate};

    #[test]
    fn recognizes_standard_termux_prefix() {
        assert!(is_termux_prefix("/data/data/com.termux/files/usr"));
    }

    #[test]
    fn recognizes_termux_prefix_under_user_data() {
        assert!(is_termux_prefix("/data/user/0/com.termux/files/usr"));
    }

    #[test]
    fn rejects_non_termux_prefix() {
        assert!(!is_termux_prefix("/usr"));
        assert!(!is_termux_prefix("/data/data/com.example/files/usr"));
    }

    #[test]
    fn truncates_long_values() {
        assert_eq!(truncate("abcdefgh", 5), "abcd…");
        assert_eq!(truncate("short", 5), "short");
    }
}
