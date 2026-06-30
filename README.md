# ptimeout-rs

`ptimeout` runs a command with a hard deadline. When the child is still alive
at the deadline it gets killed, and the tool exits with status 124 so scripts
can branch on timeouts without parsing text. Only the Rust standard library is used.

## Quick start

```sh
git clone https://github.com/ral18/ptimeout-rs
cd ptimeout-rs
cargo build --release
./target/release/ptimeout-rs 5s -- sleep 10
echo "exit: $?"
```

That run waits five seconds, kills `sleep`, and prints:

```
ptimeout: child timed out after 5s
exit: 124
```

## Usage

```
ptimeout [OPTIONS] <duration> -- <command> [args...]
```

## Flags

| Flag | Meaning |
| --- | --- |
| `-q`, `--quiet` | Skip the summary line on stderr |
| `-h`, `--help` | Print usage and exit with 0 |

## Durations

| Suffix | Unit | Example |
| --- | --- | --- |
| `ms` | milliseconds | `250ms` |
| `s` | seconds (default) | `5s`, `5` |
| `m` | minutes | `2m` |

A bare number is read as seconds; zero values and unknown suffixes are rejected.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Child exited with success |
| `1` | Child failed, or it could not be started |
| `2` | Arguments were rejected |
| `124` | Deadline reached and the child was killed |
| other | Mirrors the child exit status |

## Sample session

```sh
$ ./target/release/ptimeout-rs 250ms -- ssh -o BatchMode=yes host uptime
ptimeout: child timed out after 250ms
$ echo $?
124

$ ./target/release/ptimeout-rs 10s -- ssh -o BatchMode=yes host uptime
 14:02:11 up 41 days,  3:19,  1 user,  load average: 0.08, 0.11, 0.09
ptimeout: child exited with status 0
$ echo $?
0
```

## Tests

```sh
cargo test
```

Inline unit tests cover duration parsing and argument validation; the runner
is exercised with short `sh -c` children.
