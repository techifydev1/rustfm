mod cli;
mod commands;
mod file_system;

use std::path::{Path, PathBuf};

use clap::Parser;

use cli::{Cli, Commands};
use commands::{
    copy::{CopyType, confirm_copy_overwrite, copy_dir, copy_file},
    create::{CreateType, create_dir, create_file},
    delete::{DeleteType, confirm_deletion, delete_directory, delete_file},
    list::{EntryType, list_dirs, list_files},
    rename::{RenameType, rename_dir, rename_file},
};

use crate::commands::search::search;

fn main() {
    let cli = Cli::parse();

    match cli.commands {
        Commands::List(args) => {
            let path = args.path.as_deref().unwrap_or(".");

            println!("Exploring directory: {}", path);

            match args.entry_type {
                EntryType::Dirs => {
                    println!("====Directories====");

                    let dirs = list_dirs(Path::new(path), args.all, args.sort);
                    for dir in dirs {
                        println!("Name: {}", dir.name);
                        println!("Size: {}", dir.size);
                        println!("Hidden: {}", dir.hidden)
                    }
                }

                EntryType::Files => {
                    println!("====Files====");

                    let files = list_files(Path::new(path), args.all, args.sort);
                    for file in files {
                        println!("Name: {}", file.name);
                        println!("Size: {}", file.size);
                        println!("Type: {}", file.extension);
                        println!("Hidden: {}", file.hidden);
                    }
                }

                EntryType::All => {
                    println!("====Directories and files====");

                    let dirs = list_dirs(Path::new(path), args.all, args.sort);
                    for dir in dirs {
                        println!("Name: {}", dir.name);
                        println!("Size: {}", dir.size);
                        println!("Hidden: {}", dir.hidden)
                    }

                    let files = list_files(Path::new(path), args.all, args.sort);
                    for file in files {
                        println!("Name: {}", file.name);
                        println!("Size: {}", file.size);
                        println!("Type: {}", file.extension);
                        println!("Hidden: {}", file.hidden);
                    }
                }
            }
        }

        Commands::Create(args) => {
            let path = &args.path;
            match args.entry_type {
                CreateType::Dir => match create_dir(path, args.create_parents) {
                    Ok(_) => {
                        println!("Successfully created directory: {}", path);
                    }

                    Err(e) => {
                        eprintln!("Failed to create directory: {}", e);
                    }
                },
                CreateType::File => match create_file(path, args.create_parents) {
                    Ok(_r) => {
                        println!("Successfully created file: {}", path);
                    }

                    Err(e) => {
                        eprintln!("Failed to create file: {}", e);
                    }
                },
            }
        }

        Commands::Delete(args) => {
            let path = &args.path;
            let parsed_path = Path::new(path);

            match args.entry_type {
                DeleteType::Dir => {
                    if !args.confirm_delete {
                        if !confirm_deletion(parsed_path, args.recursive) {
                            println!("You didn't confirm the deletion");
                            return;
                        }
                    }
                    match delete_directory(parsed_path, args.recursive) {
                        Ok(_) => {
                            println!("Successfully deleted directory: {}", path);
                        }

                        Err(e) => {
                            eprintln!("Failed to delete directory: {}", e);
                        }
                    }
                }

                DeleteType::File => match delete_file(parsed_path) {
                    Ok(_) => {
                        println!("Successfully deleted file: {}", path);
                    }

                    Err(e) => {
                        eprintln!("Faield to delete file: {}", e)
                    }
                },
            }
        }

        Commands::Rename(args) => {
            let from = args.from;
            let to = args.to;

            match args.entry_type {
                RenameType::Dir => match rename_dir(&from, &to) {
                    Ok(_) => println!("Successfully renamed {} to {}", from, to),

                    Err(e) => {
                        eprintln!("Failed to rename directory: {}", e);
                    }
                },

                RenameType::File => match rename_file(&from, &to) {
                    Ok(_) => println!("Successfully renamed {} to {}", from, to),

                    Err(e) => {
                        eprintln!("Failed to rename file: {}", e);
                    }
                },
            }
        }

        Commands::Copy(args) => {
            let from = Path::new(&args.from);
            let mut to = PathBuf::from(&args.to);

            if to.is_dir() && from.is_file() {
                if let Some(file_name) = from.file_name() {
                    to.push(file_name);
                }
            }

            if to.exists() && confirm_copy_overwrite() == false {
                println!("You rejected to override, exiting...");
                return;
            }
            match args.copy_type {
                CopyType::File => match copy_file(from, &to) {
                    Ok(_) => println!(
                        "Successfully copied {} to {}",
                        from.to_string_lossy(),
                        to.to_string_lossy()
                    ),
                    Err(e) => eprintln!(
                        "Failed to copy {} to {} : {}",
                        from.to_string_lossy(),
                        to.to_string_lossy(),
                        e
                    ),
                },

                CopyType::Dir => match copy_dir(&from, &to, &from, &to) {
                    Ok(_) => println!(
                        "Successfully copied {} to {}",
                        from.to_string_lossy(),
                        to.to_string_lossy()
                    ),
                    Err(e) => eprintln!(
                        "Faield to copy {} to {} : {}",
                        from.to_string_lossy(),
                        to.to_string_lossy(),
                        e
                    ),
                },
            }
        }

        Commands::Search(args) => {
            let parsed_path = Path::new(&args.path);
            let result = search(parsed_path, &args.entry_type, &args.keyword);
            for res in result {
                println!("Name: {}", res.name);
                println!("Size: {}", res.size);
                println!("Type: {}", res.extension);
                println!("Hidden: {}", res.hidden);
            }
        }
    }
}
