use std::{
    fs,
    io::{self, Error, ErrorKind, Write, stdout},
    path::{self, Path},
};

use clap::{Args, ValueEnum};

#[derive(Args)]
pub struct CopyArgs {
    pub from: String,
    pub to: String,

    #[arg(long = "type", short = 't', value_enum)]
    pub copy_type: CopyType,
}

#[derive(Debug, ValueEnum, Clone)]
pub enum CopyType {
    File,
    Dir,
}

pub fn copy_file(from: &Path, to: &Path) -> Result<(), Error> {
    fs::copy(from, to)?;
    Ok(())
}

pub fn copy_dir(
    from: &Path,
    to: &Path,
    source_root: &Path,
    destination_root: &Path,
) -> Result<(), Error> {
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
            copy_dir(
                &entry.path(),
                &to.join(entry.file_name()),
                source_root,
                destination_root,
            )?;
        } else {
            fs::copy(&entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn any_contradiction(to: &Path, from: &Path, root_path: &Path) -> Result<bool, Error> {
    let dimensions = get_dir_dimensions(to)?;
    let striped_from = from
        .strip_prefix(root_path)
        .map_err(|error| Error::new(ErrorKind::InvalidInput, error))?;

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

pub fn confirm_copy_overwrite() -> bool {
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
