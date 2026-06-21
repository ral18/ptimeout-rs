//! Child process supervision with a hard deadline.

use std::io;
use std::process::Command;
use std::time::{Duration, Instant};

const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What happened to the supervised child.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The child finished on its own.
    Exited { code: Option<i32>, success: bool },
    /// The deadline passed and the child was killed.
    TimedOut,
}

/// Map an outcome onto the process exit status used by the CLI.
pub fn exit_code(outcome: &Outcome) -> i32 {
    match outcome {
        Outcome::Exited { code: Some(code), .. } => *code,
        Outcome::Exited { code: None, success } => {
            if *success {
                0
            } else {
                1
            }
        }
        Outcome::TimedOut => 124,
    }
}

/// Spawn `command` and wait for it until `timeout` elapses.
pub fn run_with_timeout(command: &str, args: &[String], timeout: Duration) -> io::Result<Outcome> {
    let mut child = Command::new(command).args(args).spawn()?;
    let started = Instant::now();

    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Outcome::Exited {
                code: status.code(),
                success: status.success(),
            });
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(Outcome::TimedOut);
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sh(script: &str) -> Vec<String> {
        vec!["-c".to_string(), script.to_string()]
    }

    #[test]
    fn captures_success_status() {
        let outcome = run_with_timeout("sh", &sh("exit 0"), Duration::from_secs(5)).unwrap();
        assert_eq!(
            outcome,
            Outcome::Exited {
                code: Some(0),
                success: true
            }
        );
    }

    #[test]
    fn captures_failure_status() {
        let outcome = run_with_timeout("sh", &sh("exit 3"), Duration::from_secs(5)).unwrap();
        assert_eq!(
            outcome,
            Outcome::Exited {
                code: Some(3),
                success: false
            }
        );
    }

    #[test]
    fn kills_child_that_overruns() {
        let outcome = run_with_timeout("sh", &sh("sleep 5"), Duration::from_millis(120)).unwrap();
        assert_eq!(outcome, Outcome::TimedOut);
    }

    #[test]
    fn timeout_maps_to_124() {
        assert_eq!(exit_code(&Outcome::TimedOut), 124);
    }

    #[test]
    fn missing_binary_is_an_error() {
        let result = run_with_timeout("ptimeout-missing-binary", &[], Duration::from_secs(1));
        assert!(result.is_err());
    }
}
