//! Run a child command with a hard deadline.

mod cli;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match cli::parse_args(args) {
        Ok(options) => {
            println!(
                "would run {:?} with a {:?} deadline",
                options.command, options.timeout
            );
            ExitCode::SUCCESS
        }
        Err(cli::CliError::HelpRequested) => {
            print!("{}", cli::USAGE);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("ptimeout: {error}");
            ExitCode::from(2)
        }
    }
}
