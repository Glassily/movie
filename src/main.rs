use std::{error::Error, usize};

use clap::{Parser, Subcommand};
use movie::handler::{handle_add, handle_delete, handle_edit, handle_import, handle_list, handle_login, handle_logout};

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse(); //按位置解析
    //println!("{} {}", cli.name, cli.age);

    match &cli.commands {
        Some(Commands::Login { username }) => handle_login(&username)?,

        Some(Commands::Logout) => handle_logout(),

        Some(Commands::List) => handle_list()?,

        Some(Commands::Add {
            disc,
            year,
            title,
            remark,
        }) => handle_add(*disc, year, title, remark)?,

        Some(Commands::Delete {
            disc,
            index,
            
        }) => handle_delete(disc, index)?,

        Some(Commands::Edit {
            disc,
            index,
            
        }) => handle_edit(disc, index)?,

        Some(Commands::Import {
            path,
            append,
            
        }) => handle_import(path, *append)?,

        _ => println!("No command provided or command not recognized"),
    }

    Ok(())
}

#[derive(Parser)]
#[command(version, about = "Movie app", long_about = "Movie infomation app")]
struct Cli {
    // 主命令参数
    // name: String,
    // #[arg(short, long)] // -a --age
    // age: usize,
    #[command(subcommand)]
    commands: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// User log into the system
    Login {
        /// The username of the user
        #[arg(short, long)]
        username: String,
        //cargo run -- login --username dave
    },
    /// Log out
    Logout,
    /// List all the movies
    List,
    /// Add a movie
    Add {
        /// The disc no, of the move
        #[arg(short, long)]
        disc: usize,

        /// The year when the movie was released
        #[arg(short, long)]
        year: String,

        /// The title/ file name of the movie
        #[arg(short, long)]
        title: String,

        /// Option remark of the movie
        #[arg(short, long)]
        remark: Option<String>,
    },

    /// Delete a movie
    Delete {
        /// The disc no, of the move
        #[arg(short, long)]
        disc: usize,

        /// The index of the movie in the disc
        #[arg(short, long)]
        index: usize,
    },

    /// Modify a movie
    Edit {
        /// The disc no, of the move
        #[arg(short, long)]
        disc: usize,

        /// The index of the movie in the disc
        #[arg(short, long)]
        index: usize,
    },


    /// Import movies from a file
    Import{
        /// The path of the file to import
        #[arg(short, long)]
        path: String,

        /// Whether to append to the existing list
        #[arg(short, long)]
        append: bool,

    }
}
