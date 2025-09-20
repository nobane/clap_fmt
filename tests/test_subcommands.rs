use clap::{Parser, Subcommand};
use clap_fmt::FmtArgs;
use serde::Serialize;

#[derive(Parser, Debug, Serialize)]
struct CliWithSubcommands {
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug, Serialize)]
enum Commands {
    Add {
        #[arg(short, long)]
        interactive: bool,

        #[arg(short, long)]
        force: bool,

        files: Vec<String>,
    },
    Remove {
        #[arg(short, long)]
        recursive: bool,

        #[arg(short, long)]
        force: bool,

        targets: Vec<String>,
    },
    List {
        #[arg(short, long)]
        all: bool,

        #[arg(short, long)]
        long: bool,

        #[arg(short, long)]
        human_readable: bool,
    },
}

#[test]
fn test_subcommands_add() {
    let cli = CliWithSubcommands {
        verbose: true,
        command: Commands::Add {
            interactive: true,
            force: false,
            files: vec!["file1.txt".to_string(), "file2.txt".to_string()],
        },
    };

    let result = cli.to_args();
    assert_eq!(result, vec!["--verbose", "add", "--interactive", "file1.txt", "file2.txt"]);
}

#[test]
fn test_subcommands_remove() {
    let cli = CliWithSubcommands {
        verbose: false,
        command: Commands::Remove {
            recursive: true,
            force: true,
            targets: vec!["dir1".to_string(), "dir2".to_string()],
        },
    };

    let result = cli.to_args();
    assert_eq!(result, vec!["remove", "--recursive", "--force", "dir1", "dir2"]);
}

#[test]
fn test_subcommands_list() {
    let cli = CliWithSubcommands {
        verbose: true,
        command: Commands::List {
            all: true,
            long: false,
            human_readable: true,
        },
    };

    let result = cli.to_args();
    assert_eq!(result, vec!["--verbose", "list", "--all", "--human-readable"]);
}

// Test nested subcommands
#[derive(Parser, Debug, Serialize)]
struct CliNested {
    #[command(subcommand)]
    command: TopLevel,
}

#[derive(Subcommand, Debug, Serialize)]
enum TopLevel {
    Database {
        #[command(subcommand)]
        action: DatabaseAction,
    },
    Server {
        #[arg(short, long)]
        port: u16,

        #[arg(long)]
        host: String,
    },
}

#[derive(Subcommand, Debug, Serialize)]
enum DatabaseAction {
    Create { name: String },
    Drop {
        name: String,

        #[arg(long)]
        force: bool,
    },
}

#[test]
fn test_nested_subcommands_create() {
    let cli = CliNested {
        command: TopLevel::Database {
            action: DatabaseAction::Create {
                name: "mydb".to_string(),
            },
        },
    };

    let result = cli.to_args();
    assert_eq!(result, vec!["database", "create", "mydb"]);
}

#[test]
fn test_nested_subcommands_drop() {
    let cli = CliNested {
        command: TopLevel::Database {
            action: DatabaseAction::Drop {
                name: "olddb".to_string(),
                force: true,
            },
        },
    };

    let result = cli.to_args();
    assert_eq!(result, vec!["database", "drop", "olddb", "--force"]);
}

#[test]
fn test_nested_subcommands_server() {
    let cli = CliNested {
        command: TopLevel::Server {
            port: 8080,
            host: "localhost".to_string(),
        },
    };

    let result = cli.to_args();
    assert_eq!(result, vec!["server", "--port", "8080", "--host", "localhost"]);
}