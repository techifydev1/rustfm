use std::{fs, io::Error, path::Path};

use clap::{Args, ValueEnum};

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
    pub is_dir: bool,
}

pub fn search(path: &Path, entry_type: &EntryType, keyword: &str) -> Vec<SearchResult> {
    if keyword.trim().is_empty() {
        eprintln!("Please enter at least a character to search");
        return Vec::new();
    }
    match entry_type {
        EntryType::All => {
            let response = match search_util(path, keyword) {
                Ok(res) => res,

                Err(e) => {
                    eprintln!(
                        "Failed to search files or directories: {} : {} : {}",
                        path.to_string_lossy().to_string(),
                        keyword,
                        e
                    );
                    return Vec::new();
                }
            };
            return response;
        }
        EntryType::File => {
            let response = match search_util(path, keyword) {
                Ok(mut res) => {
                    res.retain(|r| !r.is_dir);
                    res
                }

                Err(e) => {
                    eprintln!(
                        "Failed to search files: {} : {} : {}",
                        path.to_string_lossy().to_string(),
                        keyword,
                        e
                    );
                    return Vec::new();
                }
            };

            return response;
        }
        EntryType::Dirs => {
            let response = match search_util(path, keyword) {
                Ok(mut res) => {
                    res.retain(|r| r.is_dir);
                    res
                }

                Err(e) => {
                    eprintln!(
                        "Failed to search files: {} : {} : {}",
                        path.to_string_lossy().to_string(),
                        keyword,
                        e
                    );
                    return Vec::new();
                }
            };

            return response;
        }
    }
}

pub fn search_util(path: &Path, keyword: &str) -> Result<Vec<SearchResult>, Error> {
    let mut paths = Vec::new();
    let entries = fs::read_dir(path)?;
    let keyword = keyword.to_lowercase();

    for entry_result in entries {
        let entry = entry_result?;

        let extension = entry
            .path()
            .extension()
            .and_then(|os_str| os_str.to_str())
            .unwrap_or("none")
            .to_owned();

        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type()?.is_dir();

        if name.to_lowercase().contains(&keyword) || extension.to_lowercase().contains(&keyword) {
            let new_entry = SearchResult {
                name: entry.path().to_string_lossy().to_string(),
                extension,
                hidden: name.starts_with("."),
                size: entry.metadata()?.len(),
                is_dir,
            };

            paths.push(new_entry);
        }

        if is_dir {
            paths.extend(search_util(&entry.path(), &keyword)?);
        }
    }

    Ok(paths)
}