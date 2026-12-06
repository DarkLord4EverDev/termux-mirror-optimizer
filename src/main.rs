mod mirror;
mod probe;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::env;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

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
        /// Maximum number of simultaneous mirror requests.
        #[arg(long, default_value_t = 10)]
        jobs: usize,
        /// Show detailed failure classifications for unsuccessful mirrors.
        #[arg(long)]
        diagnose: bool,
        /// Write per-mirror diagnostic events as JSON Lines.
        #[arg(long, value_name = "PATH")]
        log_file: Option<PathBuf>,
        /// Show every mirror result instead of only the fastest five.
        #[arg(long)]
        all: bool,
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
        Some(Commands::Check {
            group,
            timeout,
            jobs,
            all,
            diagnose,
            log_file,
        }) => check(&group, timeout, jobs, all, diagnose, log_file),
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

fn check(
    group: &str,
    timeout: u64,
    jobs: usize,
    show_all: bool,
    diagnose: bool,
    log_file: Option<PathBuf>,
) -> Result<()> {
    if timeout == 0 {
        anyhow::bail!("timeout must be greater than zero");
    }
    if !(1..=32).contains(&jobs) {
        anyhow::bail!("jobs must be between 1 and 32");
    }

    let mirrors = discover_mirrors(group)?;
    if mirrors.is_empty() {
        anyhow::bail!("no mirrors found in group '{group}'");
    }

    let total = mirrors.len();
    let effective_jobs = jobs.min(total);
    let interactive = io::stderr().is_terminal();
    let started = Instant::now();

    if interactive {
        eprintln!("\x1b[1mTMO · MIRROR CHECK\x1b[0m");
    }

    let mut results = probe::check_mirrors(
        mirrors,
        Duration::from_secs(timeout),
        jobs,
        |completed, total| {
            if interactive {
                render_progress(completed, total, effective_jobs, started);
            }
        },
    );

    if interactive {
        eprint!("\r\x1b[2K");
        let _ = io::stderr().flush();
    }

    let elapsed = started.elapsed();
    results.sort_by(|a, b| match (a.available, b.available) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.elapsed.cmp(&b.elapsed),
    });

    let available = results.iter().filter(|result| result.available).count();
    let unavailable = results.len() - available;
    let percentage = available as f64 / results.len() as f64 * 100.0;

    println!("\nMirror check complete");
    println!("Reachable:   {available}/{total} ({percentage:.1}%)");
    println!("Unreachable: {unavailable}");
    println!(
        "Time:        {:.1}s · up to {} concurrent requests",
        elapsed.as_secs_f64(),
        effective_jobs
    );

    let reachable: Vec<_> = results.iter().filter(|result| result.available).collect();
    if !reachable.is_empty() {
        println!("\nFastest responding mirrors");
        let limit = if show_all {
            reachable.len()
        } else {
            reachable.len().min(5)
        };
        for (index, result) in reachable.iter().take(limit).enumerate() {
            println!(
                "  {:>2}. {:>6.0} ms  {}",
                index + 1,
                result.elapsed.as_secs_f64() * 1000.0,
                truncate(&result.mirror.name, 28)
            );
        }
    } else {
        println!("\nNo mirrors responded successfully.");
    }

    if show_all && unavailable > 0 {
        println!("\nUnreachable mirrors");
        for result in results.iter().filter(|result| !result.available) {
            let status = result
                .status
                .map_or_else(|| "FAILED".to_string(), |status| format!("HTTP {status}"));
            println!("  - {} ({status})", truncate(&result.mirror.name, 28));
        }
    } else if unavailable > 0 {
        println!("\nRun with --all to see unreachable mirrors.");
    }

    if diagnose {
        println!("\nDiagnostic details");
        for result in results.iter().filter(|result| !result.available) {
            let category = result.error_category.unwrap_or("UNKNOWN");
            println!(
                "  - {} · {} · {:.0} ms",
                result.mirror.name,
                category,
                result.elapsed.as_secs_f64() * 1000.0
            );
            if let Some(error) = &result.error {
                println!("      {error}");
            }
        }
        if unavailable == 0 {
            println!("  No failed mirror requests to diagnose.");
        }
    }

    if let Some(path) = log_file {
        write_diagnostic_log(&path, &results)?;
        println!("\nDiagnostic log written to {}", path.display());
    }

    println!("\nResponse time measures server responsiveness, not download throughput.");
    Ok(())
}

fn write_diagnostic_log(path: &std::path::Path, results: &[probe::ProbeResult]) -> Result<()> {
    let mut file = std::fs::File::create(path)
        .with_context(|| format!("could not create diagnostic log at {}", path.display()))?;

    for result in results {
        let line = format!(
            "{{\"mirror\":\"{}\",\"url\":\"{}\",\"method\":\"{}\",\"elapsed_ms\":{:.3},\"available\":{},\"status\":{},\"category\":{},\"error\":{}}}\n",
            json_escape(&result.mirror.name),
            json_escape(&format!("{}/dists/stable/Release", result.mirror.main_url)),
            result.method,
            result.elapsed.as_secs_f64() * 1000.0,
            result.available,
            result
                .status
                .map_or_else(|| "null".to_string(), |value| value.to_string()),
            result
                .error_category
                .map_or_else(|| "null".to_string(), |value| format!("\"{}\"", value)),
            result.error.as_deref().map_or_else(
                || "null".to_string(),
                |value| format!("\"{}\"", json_escape(value))
            ),
        );
        file.write_all(line.as_bytes())
            .with_context(|| format!("could not write diagnostic log at {}", path.display()))?;
    }
    Ok(())
}

fn json_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character.is_control() => {
                escaped.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => escaped.push(character),
        }
    }
    escaped
}

fn render_progress(completed: usize, total: usize, jobs: usize, started: Instant) {
    const SPINNER: [char; 4] = ['|', '/', '-', '\\'];
    const BAR_WIDTH: usize = 16;

    let frame = (started.elapsed().as_millis() / 100 % SPINNER.len() as u128) as usize;
    let filled = completed * BAR_WIDTH / total;
    let bar = format!("{}{}", "=".repeat(filled), ".".repeat(BAR_WIDTH - filled));

    eprint!(
        "\r\x1b[2K\x1b[36m{}\x1b[0m Checking mirrors  [{bar}] {completed}/{total}  {:.1}s  ({jobs} jobs)",
        SPINNER[frame],
        started.elapsed().as_secs_f64()
    );
    let _ = io::stderr().flush();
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
