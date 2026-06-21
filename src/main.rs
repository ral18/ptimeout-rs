//! Run a child command with a hard deadline.

mod cli;
mod runner;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let options = match cli::parse_args(args) {
        Ok(options) => options,
        Err(cli::CliError::HelpRequested) => {
            print!("{}", cli::USAGE);
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("ptimeout: {error}");
            eprintln!("usage: ptimeout [OPTIONS] <duration> -- <command> [args...]");
            return ExitCode::from(2);
        }
    };

    match runner::run_with_timeout(&options.command, &options.args, options.timeout) {
        Ok(outcome) => {
            if !options.quiet {
                report(&options, &outcome);
            }
            ExitCode::from(runner::exit_code(&outcome) as u8)
        }
        Err(error) => {
            eprintln!("ptimeout: could not start {}: {error}", options.command);
            ExitCode::from(1)
        }
    }
}

fn report(options: &cli::Options, outcome: &runner::Outcome) {
    match outcome {
        runner::Outcome::Exited {
            code: Some(code), ..
        } => {
            eprintln!("ptimeout: child exited with status {code}");
        }
        runner::Outcome::Exited { code: None, .. } => {
            eprintln!("ptimeout: child exited after a signal");
        }
        runner::Outcome::TimedOut => {
            eprintln!("ptimeout: child timed out after {:?}", options.timeout);
        }
    }
}
