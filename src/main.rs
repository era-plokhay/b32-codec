use std::env;
use std::fs;
use std::io::{self, Write};

mod codec;

use codec::{decode, encode};

#[derive(Debug, PartialEq, Eq)]
struct Options {
    command: String,
    path: String,
    padding: bool,
    lowercase: bool,
}

fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut command = None;
    let mut path = None;
    let mut padding = true;
    let mut lowercase = false;

    for arg in args {
        match arg.as_str() {
            "--no-padding" => padding = false,
            "--lowercase" => lowercase = true,
            "-h" | "--help" => return Err(usage()),
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {other}"));
            }
            other => {
                if command.is_none() {
                    command = Some(other.to_string());
                } else if path.is_none() {
                    path = Some(other.to_string());
                } else {
                    return Err("too many arguments".to_string());
                }
            }
        }
    }

    let command = command.ok_or_else(|| usage())?;
    if command != "encode" && command != "decode" {
        return Err(format!("unknown command: {command}"));
    }
    let path = path.ok_or_else(|| "missing input file".to_string())?;

    Ok(Options {
        command,
        path,
        padding,
        lowercase,
    })
}

fn usage() -> String {
    "usage: b32 <encode|decode> <FILE> [--no-padding] [--lowercase]".to_string()
}

fn run() -> Result<(), String> {
    let options = parse_args(env::args().skip(1))?;
    let input = fs::read(&options.path).map_err(|err| format!("read {}: {err}", options.path))?;

    match options.command.as_str() {
        "encode" => {
            let mut text = encode(&input, options.padding);
            if options.lowercase {
                text = text.to_ascii_lowercase();
            }
            println!("{text}");
        }
        "decode" => {
            let text = String::from_utf8(input)
                .map_err(|_| "input file is not valid UTF-8".to_string())?;
            let bytes = decode(&text).map_err(|err| format!("decode: {err}"))?;
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            handle
                .write_all(&bytes)
                .map_err(|err| format!("write output: {err}"))?;
        }
        _ => unreachable!(),
    }

    Ok(())
}

fn main() {
    if let Err(message) = run() {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_encode_defaults() {
        let options = parse_args(args(&["encode", "sample.bin"])).unwrap();
        assert_eq!(options.command, "encode");
        assert_eq!(options.path, "sample.bin");
        assert!(options.padding);
        assert!(!options.lowercase);
    }

    #[test]
    fn parses_decode_options() {
        let options =
            parse_args(args(&["decode", "data.txt", "--no-padding", "--lowercase"])).unwrap();
        assert_eq!(options.command, "decode");
        assert_eq!(options.path, "data.txt");
        assert!(!options.padding);
        assert!(options.lowercase);
    }

    #[test]
    fn rejects_unknown_command() {
        assert!(parse_args(args(&["pack", "sample.bin"])).is_err());
    }

    #[test]
    fn rejects_missing_file() {
        assert!(parse_args(args(&["encode"])).is_err());
    }
}
