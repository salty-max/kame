use core::fmt;
use std::{
    io::{self, Write},
    process::Command,
};

fn main() {
    loop {
        io::stdout()
            .write_all(b"\x1b[32m> \x1b[0m")
            .expect("Failed to write prompt");
        flush();

        let mut input = String::new();
        let n_bytes_read = io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        if n_bytes_read == 0 {
            break;
        }

        let args = parse_input(&input);
        execute_command(&args);
    }
}

fn parse_input(input: &str) -> Vec<&str> {
    let args = input.split_whitespace();
    args.collect()
}

fn execute_command(input: &Vec<&str>) {
    if input.is_empty() {
        return;
    }

    let program = &input[0];
    let args = &input[1..];

    match Command::new(program).args(args.into_iter()).spawn() {
        Ok(mut child) => {
            child.wait().expect("Failed to wait on child");
        }
        Err(_) => {
            println!("{program}: command not found");
        }
    }
}

fn flush() {
    io::stdout().flush().expect("Failed to flush stdout");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_command() {
        let input = "ls -la";
        let args = parse_input(input);
        assert_eq!(args, vec!["ls", "-la"]);
    }

    #[test]
    fn test_execute_command_echo() {
        let args = vec!["echo", "hello"];
        execute_command(&args);
    }
}
