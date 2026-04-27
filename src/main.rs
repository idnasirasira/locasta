use std::path::PathBuf;
use std::process;
use std::io::Read;

use anyhow::{Context, Result};
use chrono::{DateTime, Local, LocalResult, NaiveDate, NaiveDateTime, TimeZone};
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::Shell as CompletionShell;
use colored::Colorize;
use locasta::journal::{entries_to_json, open_db, Activity, Entry, Journal, Location};
use locasta::update::{check_latest_release, ReleaseStatus};
use tabled::settings::{object::Rows, Alignment, Format, Modify, Padding, Style};
use tabled::{Table, Tabled};

#[derive(Parser)]
#[command(name = "locasta")]
#[command(
    about = "Minimal location & activity journal for the terminal (SQLite-backed)",
    version
)]
struct Cli {
    /// SQLite database file (default: platform data directory). Falls back to env `LOCASTA_DB`.
    #[arg(long, global = true, env = "LOCASTA_DB")]
    db: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Record what you are doing and where
    Add {
        /// Activity description
        activity: String,
        /// Place or context
        #[arg(long = "at")]
        location: String,
        /// Optional note
        #[arg(long)]
        note: Option<String>,
    },
    /// Show recent entries in a compact grid
    List {
        /// Maximum number of entries (most recent first)
        #[arg(long)]
        limit: Option<usize>,
        /// Include entries at/after this date or timestamp (YYYY-MM-DD or RFC3339)
        #[arg(long)]
        since: Option<String>,
        /// Include entries at/before this date or timestamp (YYYY-MM-DD or RFC3339)
        #[arg(long)]
        until: Option<String>,
        /// Output format for scripting or terminal viewing
        #[arg(long, value_enum, default_value_t = OutputFormat::Table)]
        format: OutputFormat,
    },
    /// Fuzzy search location, activity, and notes
    Search {
        /// Text to match as an ordered subsequence (case-insensitive)
        query: String,
        /// Output format for scripting or terminal viewing
        #[arg(long, value_enum, default_value_t = OutputFormat::Table)]
        format: OutputFormat,
    },
    /// Show one entry in full, including note, by short or full ID
    Show {
        /// Short ID (8 hex digits) or full UUID
        id: String,
    },
    /// Export all entries as pretty JSON to stdout (newest first)
    Export,
    /// Import entries from an export-compatible JSON file (`-` reads stdin)
    Import {
        /// JSON file path or `-` for stdin
        source: String,
        /// Replace all existing entries before import
        #[arg(long)]
        replace: bool,
    },
    /// Remove an entry by short or full ID
    Delete {
        id: String,
    },
    /// Check for updates using GitHub Releases (see Cargo.toml `repository`)
    #[command(name = "self", subcommand)]
    SelfManage(SelfManageCmd),
    /// Generate shell completion script to stdout
    Completions {
        #[arg(value_enum)]
        shell: CompletionShell,
    },
}

#[derive(Subcommand)]
enum SelfManageCmd {
    /// Compare this binary to the latest GitHub release (read-only; needs network)
    Check,
    /// Print the release page and typical install commands (does not replace this binary)
    Upgrade,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, ValueEnum)]
enum OutputFormat {
    Table,
    Json,
}

#[derive(Tabled)]
struct ListRow {
    #[tabled(rename = "ID")]
    id: String,
    #[tabled(rename = "Date")]
    date: String,
    #[tabled(rename = "Time")]
    time: String,
    #[tabled(rename = "Location")]
    location: String,
    #[tabled(rename = "Activity")]
    activity: String,
    #[tabled(rename = "Note")]
    note: String,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e:#}");
        process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::SelfManage(sub) => self_manage(sub),
        Commands::Completions { shell } => print_completions(shell),
        cmd => {
            let mut journal = open_db(cli.db)?;
            run_journal(&mut journal, cmd)
        }
    }
}

fn print_completions(shell: CompletionShell) -> Result<()> {
    let mut cmd = Cli::command();
    let bin = cmd.get_name().to_string();
    clap_complete::generate(shell, &mut cmd, bin, &mut std::io::stdout());
    Ok(())
}

fn self_manage(cmd: SelfManageCmd) -> Result<()> {
    let repo = env!("CARGO_PKG_REPOSITORY");
    if repo.is_empty() {
        anyhow::bail!(
            "This build has no [package] repository URL. Add `repository = \"https://github.com/OWNER/REPO\"` to Cargo.toml to enable update checks."
        );
    }

    let check = check_latest_release(repo, env!("CARGO_PKG_VERSION"))?;

    match cmd {
        SelfManageCmd::Check => {
            println!("Current version: {}", check.current);
            println!("Latest release: {} ({})", check.latest_tag, check.latest);
            match check.status {
                ReleaseStatus::UpToDate => {
                    println!("{}", "You are on the latest published release.".green());
                }
                ReleaseStatus::NewerAvailable => {
                    println!(
                        "{}",
                        format!(
                            "A newer release is available: {} → open {}",
                            check.latest_tag, check.release_url
                        )
                        .yellow()
                    );
                    println!(
                        "Run `{}` for install hints.",
                        "locasta self upgrade".bold()
                    );
                }
                ReleaseStatus::AheadOfPublished => {
                    println!(
                        "{}",
                        "This binary is newer than the latest GitHub release (dev / local build?)."
                            .cyan()
                    );
                }
            }
        }
        SelfManageCmd::Upgrade => {
            println!("Latest release page:\n  {}", check.release_url);
            println!("\nTypical updates from source:");
            println!(
                "  git pull && cargo install --path . {}",
                "# from a clone of the repo".dimmed()
            );
            println!(
                "\n{}",
                "This command does not download or replace the binary automatically.".dimmed()
            );
            match check.status {
                ReleaseStatus::NewerAvailable => {
                    println!(
                        "\n{}",
                        "A newer version is published — use the release page or git pull + cargo install."
                            .yellow()
                    );
                }
                ReleaseStatus::UpToDate => {
                    println!("\n{}", "You are already on the latest published version.".green());
                }
                ReleaseStatus::AheadOfPublished => {}
            }
        }
    }

    Ok(())
}

fn run_journal(journal: &mut Journal, cmd: Commands) -> Result<()> {
    match cmd {
        Commands::SelfManage(_) => {
            unreachable!("self commands are handled before opening the database")
        }
        Commands::Completions { .. } => {
            unreachable!("completion generation is handled before opening the database")
        }
        Commands::Add {
            activity,
            location,
            note,
        } => {
            let entry = journal.add(Activity::new(activity), Location::new(location), note)?;
            println!(
                "{} Captured: {} at {}",
                "✔".green(),
                entry.activity.to_string().bold(),
                entry.location.to_string().cyan()
            );
        }
        Commands::List {
            limit,
            since,
            until,
            format,
        } => {
            render_list(journal, limit, since.as_deref(), until.as_deref(), format)?;
        }
        Commands::Search { query, format } => {
            let hits = journal.search(&query)?;
            match format {
                OutputFormat::Json => {
                    println!("{}", entries_to_json(&hits)?);
                }
                OutputFormat::Table => {
                    if hits.is_empty() {
                        println!("No entries match {:?}.", query);
                    } else {
                        print_table(hits.iter().map(list_row_from_entry).collect());
                    }
                }
            }
        }
        Commands::Show { id } => {
            let e = journal.get_by_id(&id)?;
            println!("{} {}", "ID:".bold(), e.id);
            println!(
                "{} {}",
                "When:".bold(),
                e.timestamp.format("%Y-%m-%d %H:%M %Z")
            );
            println!("{} {}", "Location:".bold(), e.location);
            println!("{} {}", "Activity:".bold(), e.activity);
            match &e.notes {
                Some(n) if !n.is_empty() => println!("{} {}", "Note:".bold(), n),
                _ => println!("{} {}", "Note:".bold(), "—".dimmed()),
            }
        }
        Commands::Export => {
            let entries = journal.list_slice(None)?;
            println!("{}", entries_to_json(&entries)?);
        }
        Commands::Delete { id } => {
            journal.delete_by_id(&id)?;
            println!("{} Entry removed.", "✔".green());
        }
        Commands::Import { source, replace } => {
            let json = read_import_source(&source)?;
            let n = journal.import_json(&json, replace)?;
            println!("{} Imported {} entr{}.", "✔".green(), n, if n == 1 { "y" } else { "ies" });
        }
    }

    Ok(())
}

fn read_import_source(source: &str) -> Result<String> {
    if source == "-" {
        let mut s = String::new();
        std::io::stdin()
            .read_to_string(&mut s)
            .map_err(anyhow::Error::from)
            .context("Failed to read import JSON from stdin.")?;
        return Ok(s);
    }
    std::fs::read_to_string(source)
        .map_err(anyhow::Error::from)
        .with_context(|| format!("Failed to read import JSON file {}.", source))
}

fn note_cell(notes: &Option<String>) -> String {
    const MAX_CHARS: usize = 40;
    match notes {
        None => "—".into(),
        Some(s) if s.is_empty() => "—".into(),
        Some(s) => {
            let count = s.chars().count();
            if count > MAX_CHARS {
                format!("{}…", s.chars().take(MAX_CHARS).collect::<String>())
            } else {
                s.clone()
            }
        }
    }
}

fn list_row_from_entry(e: &Entry) -> ListRow {
    ListRow {
        id: format!("{}", e.short_id().dimmed()),
        date: format!("{}", e.timestamp.format("%Y-%m-%d").to_string().dimmed()),
        time: format!("{}", e.timestamp.format("%H:%M").to_string().dimmed()),
        location: format!("{}", e.location.as_ref().cyan()),
        activity: e.activity.to_string(),
        note: note_cell(&e.notes),
    }
}

fn parse_bound(input: Option<&str>, is_until: bool) -> Result<Option<String>> {
    let Some(raw) = input else {
        return Ok(None);
    };
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }

    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Ok(Some(dt.with_timezone(&Local).to_rfc3339()));
    }

    if let Ok(date) = NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
        let hms = if is_until { (23, 59, 59) } else { (0, 0, 0) };
        let naive: NaiveDateTime = date
            .and_hms_opt(hms.0, hms.1, hms.2)
            .ok_or_else(|| anyhow::anyhow!("Invalid date boundary {:?}.", raw))?;
        let local_dt = match Local.from_local_datetime(&naive) {
            LocalResult::Single(v) => v,
            LocalResult::Ambiguous(early, _) => early,
            LocalResult::None => {
                anyhow::bail!(
                    "Date {:?} cannot be represented in your local timezone.",
                    raw
                )
            }
        };
        return Ok(Some(local_dt.to_rfc3339()));
    }

    anyhow::bail!(
        "Invalid --{} value {:?}. Use YYYY-MM-DD or RFC3339 (e.g. 2026-04-20T15:00:00+07:00).",
        if is_until { "until" } else { "since" },
        raw
    );
}

fn render_list(
    journal: &Journal,
    limit: Option<usize>,
    since: Option<&str>,
    until: Option<&str>,
    format: OutputFormat,
) -> Result<()> {
    let since_rfc3339 = parse_bound(since, false)?;
    let until_rfc3339 = parse_bound(until, true)?;
    let entries = journal.list_between(
        since_rfc3339.as_deref(),
        until_rfc3339.as_deref(),
        limit,
    )?;
    match format {
        OutputFormat::Json => {
            println!("{}", entries_to_json(&entries)?);
        }
        OutputFormat::Table => {
            if entries.is_empty() {
                println!("No entries yet. Use `locasta add` to capture one.");
                return Ok(());
            }
            print_table(entries.iter().map(list_row_from_entry).collect());
        }
    }
    Ok(())
}

fn print_table(rows: Vec<ListRow>) {
    let mut table = Table::new(rows);
    table
        .with(Style::ascii())
        .with(
            Modify::new(Rows::first()).with(Format::content(|s| s.bold().to_string())),
        )
        .with(Modify::new(Rows::new(1..)).with(Alignment::left()))
        .with(Padding::new(0, 1, 0, 0));
    println!("{table}");
}
