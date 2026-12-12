use std::{fs, io::Error};

use clap::{ValueEnum, Args};

#[derive(ValueEnum, Clone, Debug)]
pub enum RenameType {
    File,
    Dir,
}

#[derive(Args)]
pub struct RenameArgs {
    pub from: String,
    pub to: String,

    #[arg(long = "type", value_enum)]
    pub entry_type: RenameType,
}


pub fn rename_dir(from: &str, to: &str) -> Result<(), Error> {
    fs::rename(from, to)
}

pub fn rename_file(from: &str, to: &str) -> Result<(), Error> {
    fs::rename(from, to)
}