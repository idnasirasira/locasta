use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use locasta::journal::{open_default, Activity, Journal, Location};
use tabled::settings::{object::Rows, Alignment, Format, Modify, Padding, Style};
use tabled::{Table, Tabled};

#[derive(Parser)]
#[command(name = "locasta")]
#[command(about = "Swiss-editorial location & activity journal", version)]
struct Cli {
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
    /// Fuzzy search location and activity
    Search {
        query: String,
    },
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
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut journal = open_default()?;

    match cli.command {
        Commands::Add {
            activity,
            location,
            note,
        } => {
            journal.add(
                Activity::new(activity.clone()),
                Location::new(location.clone()),
                note,
            )?;
            println!(
                "{} Captured: {} at {}",
                "✔".green(),
                activity.bold(),
                location.cyan()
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
                let cap = hits.len();
                let mut rows = Vec::with_capacity(cap);
                for e in &hits {
                    rows.push(ListRow {
                        id: format!("{}", e.short_id().dimmed()),
                        date: format!(
                            "{}",
                            e.timestamp.format("%Y-%m-%d").to_string().dimmed()
                        ),
                        time: format!(
                            "{}",
                            e.timestamp.format("%H:%M").to_string().dimmed()
                        ),
                        location: format!("{}", e.location.as_ref().cyan()),
                        activity: e.activity.to_string(),
                    });
                }
                print_table(rows);
            }
        }
        Commands::Delete { id } => {
            journal.delete_by_id(&id)?;
            println!("{} Entry removed.", "✔".green());
        }
    }

    Ok(())
}

fn render_list(journal: &Journal, limit: Option<usize>) -> Result<()> {
    let entries = journal.list_slice(limit)?;
    let cap = entries.len();
    let mut rows = Vec::with_capacity(cap);
    for e in &entries {
        rows.push(ListRow {
            id: format!("{}", e.short_id().dimmed()),
            date: format!("{}", e.timestamp.format("%Y-%m-%d").to_string().dimmed()),
            time: format!("{}", e.timestamp.format("%H:%M").to_string().dimmed()),
            location: format!("{}", e.location.as_ref().cyan()),
            activity: e.activity.to_string(),
        });
    }

    if rows.is_empty() {
        println!("No entries yet. Use `locasta add` to capture one.");
        return Ok(());
    }

    print_table(rows);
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
