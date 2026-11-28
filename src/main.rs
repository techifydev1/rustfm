use std::{
    fs::{self},
    path::Path,
};

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "Rustfm")]
#[command(about = "A simple command line file manager")]
#[command(version = "0.1")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    /// List files and directories
    List(ListArgs),
}

#[derive(ValueEnum, Clone, Default, Debug)]
enum EntryType {
    #[default]
    All,
    Files,
    Dirs,
}

#[derive(Args, Default)]
struct ListArgs {
    /// Path to list
    path: Option<String>,

    /// List all files including hidden files
    #[arg(short, long)]
    all: bool,

    #[arg(long = "type", value_enum, default_value_t = EntryType::All)]
    entry_type: EntryType,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::List(args) => {
            let path = args.path.as_deref().unwrap_or(".");

            println!("Exploring directory: {}", path);

            match args.entry_type {
                EntryType::Dirs => {

                    println!("====Directories====");

                    let dirs = list_dirs(Path::new(path));
                    for dir in dirs {
                        println!("Name: {}", dir.name);
                        println!("Size: {}", dir.size);
                        println!("Hidden: {}", dir.hidden)
                    }
                }

                EntryType::Files => {

                    println!("====Files====");

                    let files = list_files(Path::new(path));
                    for file in files {
                        println!("Name: {}", file.name);
                        println!("Size: {}", file.size);
                        println!("Type: {}", file.extension);
                        println!("Hidden: {}", file.hidden);
                    }
                }

                EntryType::All => {

                    println!("====Directories and files====");

                    let dirs = list_dirs(Path::new(path));
                    for dir in dirs {
                        println!("Name: {}", dir.name);
                        println!("Size: {}", dir.size);
                        println!("Hidden: {}", dir.hidden)
                    }

                    let files = list_files(Path::new(path));
                    for file in files {
                        println!("Name: {}", file.name);
                        println!("Size: {}", file.size);
                        println!("Type: {}", file.extension);
                        println!("Hidden: {}", file.hidden);
                    }
                }
            }

        }
    }
}

struct File {
    name: String,
    extension: String,
    hidden: bool,
    size: u64,
}

fn list_files(path: &Path) -> Vec<File> {
    if !path.is_dir() {
        eprint!("Provided path is not a directory");
        return Vec::new();
    }

    let mut files: Vec<File> = Vec::new();

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Failed to read directory {}", e);
            return Vec::new();
        }
    };

    for entry_result in entries {
        match entry_result {
            Ok(entry) => {
                let metadata = match entry.metadata() {
                    Ok(meta) => meta,
                    Err(e) => {
                        eprintln!("Failed to get file's metadata: {}", e);
                        continue;
                    }
                };

                if metadata.is_dir() {
                    continue;
                }

                let extension = entry
                    .path()
                    .extension()
                    .and_then(|os_str| os_str.to_str())
                    .unwrap_or("none")
                    .to_owned();

                let file = File {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    extension: extension,
                    hidden: entry
                        .file_name()
                        .to_string_lossy()
                        .to_owned()
                        .starts_with("."),
                    size: metadata.len(),
                };

                files.push(file);
            }

            Err(e) => {
                eprintln!("Failed to read an entry: {}", e);
            }
        }
    }
    return files;
}

struct Directory {
    name: String,
    hidden: bool,
    size: u64,
}

fn list_dirs(path: &Path) -> Vec<Directory> {
    if !path.is_dir() {
        eprint!("Provided path is not a directory");
        return Vec::new();
    }

    let mut dirs: Vec<Directory> = Vec::new();

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Failed to read directory {}", e);
            return Vec::new();
        }
    };

    for entry_result in entries {
        match entry_result {
            Ok(entry) => {
                let metadata = match entry.metadata() {
                    Ok(meta) => meta,
                    Err(e) => {
                        eprintln!("Failed to get file's metadata: {}", e);
                        continue;
                    }
                };

                if metadata.is_file() {
                    continue;
                }

                let dir = Directory {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    hidden: entry
                        .file_name()
                        .to_string_lossy()
                        .to_owned()
                        .starts_with("."),
                    size: metadata.len(),
                };

                dirs.push(dir);
            }

            Err(e) => {
                eprintln!("Failed to read an entry: {}", e);
            }
        }
    }
    return dirs;
}
