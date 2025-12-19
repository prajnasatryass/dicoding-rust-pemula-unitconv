use std::error::Error;

use clap::Parser;

mod cli;
mod convert;
mod history;
mod unit;
use crate::{convert::convert_unit, history::print_history, unit::list_supported_units};
use cli::{CLI, Command};

fn main() -> Result<(), Box<dyn Error>> {
    let cli = CLI::parse();

    match cli.command {
        Command::Convert { from, to, value } => {
            convert_unit(from, to, value)?;
        }
        Command::List => {
            list_supported_units();
        }
        Command::History => {
            print_history()?;
        }
    }

    Ok(())
}
