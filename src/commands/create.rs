use std::{
    fs::{self, OpenOptions},
    io::Error,
    path::Path,
};

use clap::{Args, ValueEnum};

#[derive(ValueEnum, Clone, Debug)]
pub enum CreateType {
    File,
    Dir,
}

#[derive(Args)]
pub struct CreateArgs {
    #[arg(value_enum, long = "type")]
    pub entry_type: CreateType,

    /// Name or path of item to create
    pub path: String,

    /// Creates the preceding directories if it doesn't exist
    #[arg(long = "parents")]
    pub create_parents: bool,
}

pub fn create_dir(path: &str, create_parent: bool) -> Result<(), Error> {
    if create_parent {
        fs::create_dir_all(path)?;
    } else {
        fs::create_dir(path)?;
    };
    Ok(())
}

pub fn create_file(path: &str, create_parent: bool) -> Result<(), Error> {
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
