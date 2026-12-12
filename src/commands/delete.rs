use std::{fs, io::{self, Error, Write as _}, path::Path};

use clap::{ValueEnum, Args};

#[derive(ValueEnum, Clone, Debug)]
pub enum DeleteType {
    File,
    Dir,
}

#[derive(Args)]
pub struct DeleteArgs {
    #[arg(value_enum, long = "type")]
    pub entry_type: DeleteType,

    pub path: String,

    #[arg(long)]
    pub recursive: bool,

    #[arg(long = "yes", short = 'y')]
    pub confirm_delete: bool,
}

pub fn delete_directory(path: &Path, recursive: bool) -> Result<(), Error> {
    if recursive {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_dir(path)?;
    };
    Ok(())
}

pub fn delete_file(path: &Path) -> Result<(), Error> {
    fs::remove_file(path)?;
    Ok(())
}

pub fn confirm_deletion(path: &Path, recursive: bool) -> bool {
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