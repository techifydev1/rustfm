use std::{
    fs::{self, OpenOptions},
    io::{self, Error, ErrorKind, Write, stdout},
    path::{self, Path, PathBuf},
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

/// Available commands
#[derive(Subcommand)]
enum Commands {
    /// List files and directories
    List(ListArgs),

    /// Create files and directories
    Create(CreateArgs),

    /// Delete file and directory
    Delete(DeleteArgs),

    /// Rename files and Directories
    Rename(RenameArgs),

    /// Copy File/ Directories
    Copy(CopyArgs),
}

#[derive(ValueEnum, Clone, Default, Debug)]
enum EntryType {
    #[default]
    All,
    Files,
    Dirs,
}

#[derive(ValueEnum, Clone, Debug)]
enum CreateType {
    File,
    Dir,
}

#[derive(ValueEnum, Clone, Debug)]
enum DeleteType {
    File,
    Dir,
}

#[derive(Args)]
struct CreateArgs {
    #[arg(value_enum, long = "type")]
    entry_type: CreateType,

    /// Name or path of item to create
    path: String,

    /// Creates the preceding directories if it doesn't exist
    #[arg(long = "parents")]
    create_parents: bool,
}

#[derive(Args)]
struct DeleteArgs {
    #[arg(value_enum, long = "type")]
    entry_type: DeleteType,

    path: String,

    #[arg(long)]
    recursive: bool,

    #[arg(long = "yes", short = 'y')]
    confirm_delete: bool,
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

    /// Sorts the output
    #[arg(short, long)]
    sort: bool,
}

#[derive(Args)]
struct CopyArgs {
    from: String,
    to: String,

    #[arg(long = "type", short = 't', value_enum)]
    copy_type: CopyType,
}

#[derive(Debug, ValueEnum, Clone)]
enum CopyType {
    File,
    Dir,
}

#[derive(ValueEnum, Clone, Debug)]
enum RenameType {
    File,
    Dir,
}

#[derive(Args)]
struct RenameArgs {
    from: String,
    to: String,

    #[arg(long = "type", value_enum)]
    entry_type: RenameType,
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
    }
}

struct File {
    name: String,
    extension: String,
    hidden: bool,
    size: u64,
}

fn list_files(path: &Path, include_hidden: bool, sort: bool) -> Vec<File> {
    if !path.is_dir() {
        eprintln!("Provided path is not a directory");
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
                if !include_hidden
                    && entry
                        .file_name()
                        .to_string_lossy()
                        .into_owned()
                        .starts_with(".")
                {
                    continue;
                }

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
    if sort {
        files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }
    return files;
}

struct Directory {
    name: String,
    hidden: bool,
    size: u64,
}

fn list_dirs(path: &Path, include_hidden: bool, sort: bool) -> Vec<Directory> {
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

                if !include_hidden
                    && entry
                        .file_name()
                        .to_string_lossy()
                        .into_owned()
                        .starts_with(".")
                {
                    continue;
                }

                if !metadata.is_dir() {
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
    if sort {
        dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }
    return dirs;
}

fn create_dir(path: &str, create_parent: bool) -> Result<(), Error> {
    if create_parent {
        fs::create_dir_all(path)?;
    } else {
        fs::create_dir(path)?;
    };
    Ok(())
}

fn create_file(path: &str, create_parent: bool) -> Result<(), Error> {
    let parsed_path = Path::new(path);
    if create_parent {
        if let Some(parent) = parsed_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
    };
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(parsed_path)?;
    Ok(())
}

fn delete_directory(path: &Path, recursive: bool) -> Result<(), Error> {
    if recursive {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_dir(path)?;
    };
    Ok(())
}

fn delete_file(path: &Path) -> Result<(), Error> {
    fs::remove_file(path)?;
    Ok(())
}

fn rename_dir(from: &str, to: &str) -> Result<(), Error> {
    fs::rename(from, to)
}

fn rename_file(from: &str, to: &str) -> Result<(), Error> {
    fs::rename(from, to)
}

fn confirm_deletion(path: &Path, recursive: bool) -> bool {
    if recursive {
        println!(
            "You are about to delete {} and its children",
            path.display()
        );
    } else {
        println!("You're about to delete {}", path.display());
    };

    println!("Are you sure you want to continue? [y/N]");

    if io::stdout().flush().is_err() {
        return false;
    };

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return false;
    };

    matches!(input.trim().to_lowercase().as_str(), "y" | "yes")
}

fn copy_file(from: &Path, to: &Path) -> Result<(), Error> {
    fs::copy(from, to)?;
    Ok(())
}

fn copy_dir(from: &Path, to: &Path, source_root: &Path, destination_root: &Path) -> Result<(), Error> {
    let abs_from_path = path::absolute(from)?;
    let abs_to_path = path::absolute(to)?;

    if abs_to_path.starts_with(&abs_from_path) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "Cannot copy a directory into itself or one of its subdirectories",
        ));
    };

    if any_contradiction(&destination_root, &from, source_root)? {
        if !confirm_copy_overwrite() {
            // eprintln!("You didnn't confirm if to overwrite file/directory");
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "You didn't confirm if to overwrite file/directory",
            ));
        }
    }

    fs::create_dir_all(to)?;
    let entries = fs::read_dir(from)?;
    for entry in entries {
        let entry = entry?;
        let typ = entry.file_type()?;
        if any_contradiction(&destination_root, &entry.path(), source_root)? {
            if !confirm_copy_overwrite() {
                // eprintln!("You didnn't confirm if to overwrite file/directory");
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    "You didnn't confirm if to overwrite file/directory",
                ));
            }
        }
        if typ.is_dir() {
            copy_dir(&entry.path(), &to.join(entry.file_name()), source_root, destination_root)?;
        } else {
            fs::copy(&entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn confirm_copy_overwrite() -> bool {
    println!("This file/directory already exists, will you like to override it? [y/N]");
    if stdout().flush().is_err() {
        return false;
    }
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return false;
    };
    matches!(input.trim().to_lowercase().as_str(), "y" | "yes")
}

fn any_contradiction(to: &Path, from: &Path, root_path: &Path) -> Result<bool, Error> {
    let dimensions = get_dir_dimensions(to)?;
    let striped_from = from
        .strip_prefix(root_path)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;

    Ok(dimensions.iter().any(|dir| {
        Path::new(dir)
            .strip_prefix(to)
            .is_ok_and(|relative| relative == striped_from)
    }))
}

fn get_dir_dimensions(path: &Path) -> Result<Vec<String>, Error> {
    fn collect_dimensions(path: &Path, dims: &mut Vec<String>) -> Result<(), Error> {
        if path.is_dir() {
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                let child_path = entry.path();
                dims.push(child_path.to_string_lossy().to_string());

                if entry.file_type()?.is_dir() {
                    collect_dimensions(&child_path, dims)?;
                }
            }
        }
        Ok(())
    }

    let mut dims = Vec::new();
    collect_dimensions(path, &mut dims)?;
    Ok(dims)
}
