use std::io::{self, Write};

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

        io::stdout()
            .write_all(input.as_bytes())
            .expect("Failed to write user input");
        flush();
    }
}

fn flush() {
    io::stdout().flush().expect("Failed to flush stdout");
}
