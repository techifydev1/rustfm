use std::path::Path;

use clap::{Args, ValueEnum};

use crate::commands::list::{list_dirs, list_files};

#[derive(Args, Default)]
pub struct SearchArgs {
    pub path: String,

    #[arg(long = "type", value_enum, default_value_t = EntryType::All)]
    pub entry_type: EntryType,

    pub keyword: String,
}

#[derive(ValueEnum, Clone, Default, Debug)]
pub enum EntryType {
    #[default]
    All,
    File,
    Dirs,
}

pub struct SearchResult {
    pub name: String,
    pub extension: String,
    pub hidden: bool,
    pub size: u64,
}

pub fn search(path: &Path, entry_type: &EntryType, keyword: &str) -> Vec<SearchResult> {
    match entry_type {
        EntryType::All => {
            let mut entries: Vec<SearchResult> = Vec::new();
            let files = list_files(path, true, true);
            let dirs = list_dirs(path, true, true);
            for file in files {
                if !file.name.to_lowercase().contains(&keyword.to_lowercase()) && !file.extension.to_lowercase().contains(&keyword.to_lowercase()) {
                    continue;
                }
                let new_entry = SearchResult {
                    name: file.name,
                    extension: file.extension,
                    hidden: file.hidden,
                    size: file.size,
                };
                entries.push(new_entry);
            }

            for dir in dirs {
                if !dir.name.to_lowercase().contains(&keyword.to_lowercase()) {
                    continue;
                }
                let new_entry = SearchResult {
                    name: dir.name,
                    extension: String::new(),
                    hidden: dir.hidden,
                    size: dir.size,
                };
                entries.push(new_entry);
            }
            return entries;
        }
        EntryType::File => {
            let mut entries: Vec<SearchResult> = Vec::new();
            let files = list_files(path, true, true);
            for file in files {
                if !file.name.to_lowercase().contains(&keyword.to_lowercase()) && !file.extension.to_lowercase().contains(&keyword.to_lowercase()) {
                    continue;
                }
                let new_entry = SearchResult {
                    name: file.name,
                    extension: file.extension,
                    hidden: file.hidden,
                    size: file.size,
                };
                entries.push(new_entry);
            }
            return entries;
        }
        EntryType::Dirs => {
            let mut entries: Vec<SearchResult> = Vec::new();
            let dirs = list_dirs(path, true, true);
            for dir in dirs {
                if !dir.name.to_lowercase().contains(&keyword.to_lowercase()) {
                    continue;
                }
                let new_entry = SearchResult {
                    name: dir.name,
                    extension: String::new(),
                    hidden: dir.hidden,
                    size: dir.size,
                };
                entries.push(new_entry);
            }
            return entries;
        }
    }
}
