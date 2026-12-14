use clap::{Parser, Subcommand};

use crate::commands::{
    copy::CopyArgs, create::CreateArgs, delete::DeleteArgs, list::ListArgs, rename::RenameArgs, search::SearchArgs,
};

#[derive(Subcommand)]
pub enum Commands {
    /// List files and directories
    List(ListArgs),

    /// Create files and directories
    Create(CreateArgs),

    /// Delete file and directory
    Delete(DeleteArgs),

    /// Rename file and directory
    Rename(RenameArgs),

    /// Copy args
    Copy(CopyArgs),

    /// Search for files and directory
    Search(SearchArgs)
}

#[derive(Parser)]
#[command(name = "Rustfm")]
#[command(about = "A simple command line file manager")]
#[command(version = "0.1")]
pub struct Cli {
    #[command(subcommand)]
    pub commands: Commands,
}
