# Kame Shell - Design Document

## 1. Overview
Kame is a minimalist, POSIX-like shell written in Rust. The goal is to provide a fully functional command-line interface while serving as a learning platform for Rust systems programming concepts.

## 2. Architecture
The shell operates in a classic Read-Eval-Print Loop (REPL):

1.  **Read:** Capture user input from `stdin`.
2.  **Parse:** Tokenize the input and build a command structure.
3.  **Execute:** Run the command (either a built-in or an external process).
4.  **Wait:** Wait for the process to finish (unless backgrounded).
5.  **Repeat.**

### 2.1 Core Components

#### A. The Lexer & Parser
-   **Input:** Raw string (e.g., `ls -la | grep "foo"`)
-   **Output:** An Abstract Syntax Tree (AST) or a structured `CommandLine` object.
-   **Responsibility:** Handling whitespace, quotes (single/double), and special characters (`|`, `>`, `<`, `&`).

#### B. The Executor
-   **Input:** Parsed Command.
-   **Responsibility:**
    -   Identify if the command is a **Built-in** (run in the shell process) or **External** (fork/exec).
    -   Manage file descriptors for redirection.
    -   Set up pipes for inter-process communication.

#### C. Built-in Registry
-   Commands that *must* modify the shell's state directly:
    -   `cd`: Changes the current working directory of the shell process.
    -   `exit`: Terminates the shell.
    -   `export`: Modifies environment variables.

## 3. Data Structures (Draft)

```rust
enum Command {
    Simple {
        program: String,
        args: Vec<String>,
    },
    Pipeline {
        left: Box<Command>,
        right: Box<Command>,
    },
}

struct ShellState {
    // Environment variables, current directory, history, etc.
    env: HashMap<String, String>,
    last_exit_code: i32,
}
```

## 4. Key Rust Concepts
-   **Ownership & Borrowing:** Managing command strings and arguments.
-   **Error Handling:** Using `Result<T, E>` for robust failure modes (e.g., command not found, permission denied).
-   **System Calls:** Using `std::process::Command`, `std::os::unix` for low-level process control.
-   **Lifetimes:** Ensuring parsed tokens are valid during execution.

## 5. Difficulty Assessment
**Rating: Medium-High**
-   **Complexity:** High. Requires understanding of OS internals (file descriptors, signals, process groups).
-   **Rust Specifics:** Heavy use of `std::ffi`, `std::io`, and potentially `unsafe` if we go deep into signal handling or raw terminal modes.
