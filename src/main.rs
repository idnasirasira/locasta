use std::path::PathBuf;
use std::process;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use locasta::journal::{entries_to_json, open_db, Activity, Entry, Journal, Location};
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
    },
    /// Fuzzy search location and activity (notes are not searched)
    Search {
        /// Text to match as an ordered subsequence (case-insensitive)
        query: String,
    },
    /// Show one entry in full, including note, by short or full ID
    Show {
        /// Short ID (8 hex digits) or full UUID
        id: String,
    },
    /// Export all entries as pretty JSON to stdout (newest first)
    Export,
    /// Remove an entry by short or full ID
    Delete {
        id: String,
    },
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
    let mut journal = open_db(cli.db)?;

    match cli.command {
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
        Commands::List { limit } => {
            render_list(&journal, limit)?;
        }
        Commands::Search { query } => {
            let hits = journal.search(&query)?;
            if hits.is_empty() {
                println!("No entries match {:?}.", query);
            } else {
                print_table(hits.iter().map(list_row_from_entry).collect());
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
    }

    Ok(())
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

fn render_list(journal: &Journal, limit: Option<usize>) -> Result<()> {
    let entries = journal.list_slice(limit)?;
    if entries.is_empty() {
        println!("No entries yet. Use `locasta add` to capture one.");
        return Ok(());
    }

    print_table(entries.iter().map(list_row_from_entry).collect());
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
