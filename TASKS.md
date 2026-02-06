# Kame Shell - Task List

## Phase 1: Basic REPL
- [x] Implement main loop
- [x] Print prompt
- [x] Handle EOF (Ctrl+D) to exit gracefully

## Phase 2: Command Parsing
- [ ] Write failing test for `parse_input` (splitting by whitespace)
- [ ] Implement `parse_input` to pass the test
- [ ] Handle extra whitespace (e.g., `ls   -la`)

## Phase 3: Execution
- [ ] Write failing test for executing a simple command (e.g., `echo`)
- [ ] Implement `execute_command` using `std::process::Command`
- [ ] Handle "command not found" errors gracefully

## Phase 4: Built-ins
- [ ] Implement `exit` command
- [ ] Implement `cd` command (change process working directory)

## Phase 5: Advanced Parsing
- [ ] Handle single quotes `'foo bar'`
- [ ] Handle double quotes `"foo bar"`

## Phase 6: Redirection & Pipes
- [ ] Implement output redirection `>`
- [ ] Implement input redirection `<`
- [ ] Implement pipes `|`
