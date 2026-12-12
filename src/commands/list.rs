use std::{fs, path::Path};

use clap::{Args, ValueEnum};

#[derive(Args, Default)]
pub struct ListArgs {
    /// Path to list
    pub path: Option<String>,

    /// List all files including hidden files
    #[arg(short, long)]
    pub all: bool,

    #[arg(long = "type", value_enum, default_value_t = EntryType::All)]
    pub entry_type: EntryType,

    /// Sorts the output
    #[arg(short, long)]
    pub sort: bool,
}

#[derive(ValueEnum, Clone, Default, Debug)]
pub enum EntryType {
    #[default]
    All,
    Files,
    Dirs,
}

pub struct Directory {
    pub name: String,
    pub hidden: bool,
    pub size: u64,
}

pub struct File {
    pub name: String,
    pub extension: String,
    pub hidden: bool,
    pub size: u64,
}

pub fn list_dirs(path: &Path, include_hidden: bool, sort: bool) -> Vec<Directory> {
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

pub fn list_files(path: &Path, include_hidden: bool, sort: bool) -> Vec<File> {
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