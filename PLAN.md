# Kame Shell - Implementation Plan

This project will be built using **Test-Driven Development (TDD)**. We will not write implementation code without a failing test.

## Phase 1: The Skeleton (REPL)
**Goal:** A running loop that can read input and print it back.
1.  **Test:** Input "echo hello" -> Output "echo hello" (Mocking stdin/stdout).
2.  **Impl:** Basic `loop { read_line } `.
3.  **Concept:** `std::io::Stdin`, `std::io::Stdout`, `BufRead`.

## Phase 2: Executing External Commands
**Goal:** Actually running `ls`, `grep`, etc.
1.  **Test:** Execute `true` -> Exit code 0. Execute `false` -> Exit code 1.
2.  **Impl:** Parse string by splitting on whitespace. Use `std::process::Command`.
3.  **Concept:** `Child` processes, `ExitStatus`, `Result`.

## Phase 3: Built-in Commands
**Goal:** Implement `cd` and `exit`.
1.  **Test:** `cd /tmp` -> `env::current_dir()` is `/tmp`.
2.  **Impl:** Check command name before `Command::new`.
3.  **Concept:** Process state vs. Child process state.

## Phase 4: Parsing & Quotes
**Goal:** Handle `echo "hello world"` as one argument.
1.  **Test:** `echo "a b"` -> Args: `["echo", "a b"]`.
2.  **Impl:** A proper Lexer (state machine).
3.  **Concept:** String parsing, Iterators.

## Phase 5: Redirection & Pipes
**Goal:** `ls > file.txt` and `ls | grep cargo`.
1.  **Test:** `echo hello > test.txt` -> File contains "hello".
2.  **Impl:** `std::process::Stdio`.
3.  **Concept:** File descriptors, standard streams.

## Phase 6: Environment Variables
**Goal:** `export FOO=bar` and `echo $FOO`.
1.  **Test:** Set var, read var.
2.  **Impl:** `HashMap` in Shell struct.

## Phase 7: Signal Handling (Ctrl+C)
**Goal:** Ctrl+C kills the child process, not the shell.
1.  **Impl:** `ctrlc` crate or `signal-hook`.
