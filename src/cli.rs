//! Argument parsing for the ptimeout binary.

use std::fmt;
use std::time::Duration;

pub const USAGE: &str = "\
ptimeout - run a command with a hard timeout

Usage:
  ptimeout [OPTIONS] <duration> -- <command> [args...]

Options:
  -q, --quiet   Suppress the summary line on stderr
  -h, --help    Print this message
";

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub timeout: Duration,
    pub command: String,
    pub args: Vec<String>,
    pub quiet: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CliError {
    MissingTimeout,
    MissingSeparator,
    MissingCommand,
    UnknownFlag(String),
    BadDuration(String),
    HelpRequested,
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::MissingTimeout => write!(f, "missing <duration> argument"),
            CliError::MissingSeparator => write!(f, "expected -- before the command"),
            CliError::MissingCommand => write!(f, "missing command after --"),
            CliError::UnknownFlag(flag) => write!(f, "unknown flag {flag}"),
            CliError::BadDuration(raw) => write!(f, "cannot parse duration {raw:?}"),
            CliError::HelpRequested => write!(f, "help requested"),
        }
    }
}

/// Parse `5`, `5s`, `250ms` or `2m` into a duration.
pub fn parse_duration(raw: &str) -> Result<Duration, CliError> {
    let text = raw.trim();
    if text.is_empty() {
        return Err(CliError::BadDuration(raw.to_string()));
    }

    let (digits, unit) = if let Some(rest) = text.strip_suffix("ms") {
        (rest, "ms")
    } else if let Some(rest) = text.strip_suffix('s') {
        (rest, "s")
    } else if let Some(rest) = text.strip_suffix('m') {
        (rest, "m")
    } else {
        (text, "s")
    };

    let value: u64 = digits
        .parse()
        .map_err(|_| CliError::BadDuration(raw.to_string()))?;
    if value == 0 {
        return Err(CliError::BadDuration(raw.to_string()));
    }

    let millis = match unit {
        "ms" => value,
        "s" => value.saturating_mul(1_000),
        "m" => value.saturating_mul(60_000),
        _ => return Err(CliError::BadDuration(raw.to_string())),
    };
    Ok(Duration::from_millis(millis))
}

/// Split the argv tail into options, the deadline and the child command.
pub fn parse_args(args: Vec<String>) -> Result<Options, CliError> {
    let mut quiet = false;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "-q" | "--quiet" => {
                quiet = true;
                index += 1;
            }
            "-h" | "--help" => return Err(CliError::HelpRequested),
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(CliError::UnknownFlag(other.to_string()));
            }
            _ => break,
        }
    }

    let raw_timeout = args.get(index).ok_or(CliError::MissingTimeout)?;
    let timeout = parse_duration(raw_timeout)?;
    index += 1;

    match args.get(index) {
        Some(separator) if separator == "--" => index += 1,
        Some(_) => return Err(CliError::MissingSeparator),
        None => return Err(CliError::MissingCommand),
    }

    let command = args.get(index).cloned().ok_or(CliError::MissingCommand)?;
    index += 1;
    let rest = args[index..].to_vec();

    Ok(Options {
        timeout,
        command,
        args: rest,
        quiet,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn parses_seconds_with_suffix() {
        assert_eq!(parse_duration("5s").unwrap(), Duration::from_secs(5));
    }

    #[test]
    fn parses_milliseconds() {
        assert_eq!(parse_duration("250ms").unwrap(), Duration::from_millis(250));
    }

    #[test]
    fn parses_minutes() {
        assert_eq!(parse_duration("2m").unwrap(), Duration::from_secs(120));
    }

    #[test]
    fn bare_number_means_seconds() {
        assert_eq!(parse_duration("7").unwrap(), Duration::from_secs(7));
    }

    #[test]
    fn rejects_zero_and_garbage() {
        assert_eq!(
            parse_duration("0s"),
            Err(CliError::BadDuration("0s".to_string()))
        );
        assert!(parse_duration("soon").is_err());
    }

    #[test]
    fn splits_command_after_separator() {
        let options = parse_args(owned(&["5s", "--", "sleep", "10"])).unwrap();
        assert_eq!(options.timeout, Duration::from_secs(5));
        assert_eq!(options.command, "sleep");
        assert_eq!(options.args, vec!["10".to_string()]);
        assert!(!options.quiet);
    }

    #[test]
    fn quiet_flag_is_accepted_first() {
        let options = parse_args(owned(&["--quiet", "1s", "--", "true"])).unwrap();
        assert!(options.quiet);
    }

    #[test]
    fn missing_separator_is_reported() {
        assert_eq!(
            parse_args(owned(&["5s", "sleep"])),
            Err(CliError::MissingSeparator)
        );
    }

    #[test]
    fn unknown_flag_is_reported() {
        assert_eq!(
            parse_args(owned(&["--loud", "5s", "--", "true"])),
            Err(CliError::UnknownFlag("--loud".to_string()))
        );
    }

    #[test]
    fn help_is_signalled() {
        assert_eq!(parse_args(owned(&["--help"])), Err(CliError::HelpRequested));
    }
}
