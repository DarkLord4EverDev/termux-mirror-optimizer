use clap::{Parser, Subcommand};
use std::env;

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
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Doctor) => doctor(),
        None => {
            println!("No command supplied. Run 'tmo-mirrors --help' to see available commands.");
        }
    }
}

fn doctor() {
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
}

fn is_termux_prefix(prefix: &str) -> bool {
    prefix.ends_with("/com.termux/files/usr")
}

#[cfg(test)]
mod tests {
    use super::is_termux_prefix;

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
}
