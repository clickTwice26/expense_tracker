# cargo-expense-tracker – Architecture and Structure

This document explains how this Cargo-based CLI project is structured and how each part works.

The goal is:
- Keep the CLI code clean and small
- Keep business logic testable and reusable
- Keep all interaction with Cargo and the system in one clear place

---

## 1. What This Project Is

This is a Rust binary crate named `cargo-expense-tracker`.

It is designed as a CLI that you run with Cargo:

```bash
cargo run -- greet Alice
```

Later you can install it:

```bash
cargo install --path .
cargo-expense-tracker greet Alice
```

Right now it has a simple demo command:
- `greet <name>` → prints a greeting and the installed Cargo version

The main value of this project is the **structure**, not the current feature.

---

## 2. High-Level Folder Structure

Project root:

```text
.
├── Cargo.toml
├── README.md
├── docs
│   └── architecture.md
└── src
    ├── main.rs
    ├── lib.rs
    ├── cli.rs
    ├── commands
    │   ├── mod.rs
    │   └── greet.rs
    ├── domain
    │   ├── mod.rs
    │   └── greeter.rs
    └── infrastructure
        ├── mod.rs
        └── cargo_api.rs
```

Short summary:
- `Cargo.toml` – crate configuration, dependencies, metadata
- `src/main.rs` – small entry point: parses CLI and calls into the library
- `src/lib.rs` – connects modules together and exposes `run` function
- `src/cli.rs` – command line arguments and subcommands (using `clap`)
- `src/commands/` – code for each CLI command (orchestration layer)
- `src/domain/` – pure business logic (no IO, easy to test)
- `src/infrastructure/` – interaction with Cargo and the system (IO, processes)
- `docs/` – documentation about how the project works

Each of these pieces has a clear responsibility, which makes the project easier to grow.

---

## 3. Cargo.toml

File: `Cargo.toml`

Key points:
- `[package]` section:
  - `name = "cargo-expense-tracker"` – the crate/binary name
  - `version` and `edition` – standard Rust metadata
- `[dependencies]`:
  - `clap` – library for parsing command line arguments
  - `anyhow` – ergonomic error handling

This file tells Cargo:
- What to build
- Which libraries to download
- How to compile the project

---

## 4. Program Flow Overview

This is the high-level flow when you run:

```bash
cargo run -- greet Alice
```

1. Cargo runs the binary defined by this crate:
   - It builds and runs `src/main.rs`.
2. `main.rs`:
   - Uses `cli::parse()` to read command line arguments.
   - Calls `run(cli)` from `lib.rs`.
3. `lib.rs`:
   - Calls `commands::dispatch(cli.command)`.
4. `commands::dispatch`:
   - Matches the subcommand (`greet`) and calls the handler in `commands/greet.rs`.
5. `commands/greet.rs`:
   - Uses `domain::greeter::greet` to build the greeting string.
   - Uses `infrastructure::cargo_api::cargo_version` to get the Cargo version.
   - Prints the results.

So the path is:

`main.rs` → `cli.rs` → `lib.rs` → `commands/mod.rs` → `commands/greet.rs` → `domain/greeter.rs` and `infrastructure/cargo_api.rs`

---

## 5. main.rs – Entry Point

File: `src/main.rs`

Responsibility:
- Small entry point that wires everything together.
- It should not contain business logic.

Steps it performs:
1. `cli::parse()` – parse command line into a `Cli` struct.
2. `run(cli)` – pass the parsed data into the library.
3. Return `anyhow::Result<()>` – so errors can be handled in a unified way.

This file is intentionally small so it is easy to read and maintain.

---

## 6. lib.rs – Library and Orchestration

File: `src/lib.rs`

Responsibilities:
- Declare and re-export modules:
  - `pub mod cli;`
  - `pub mod commands;`
  - `pub mod domain;`
  - `pub mod infrastructure;`
- Define the main library entry function:
  - `pub fn run(cli: Cli) -> anyhow::Result<()>`

How it works:
- `run` takes the parsed `Cli` value.
- It extracts the `command` field.
- It calls `commands::dispatch(cli.command)` to handle it.

Result:
- `lib.rs` is the central place connecting CLI parsing with command execution.

---

## 7. cli.rs – Command Line Interface

File: `src/cli.rs`

Responsibilities:
- Define how the CLI looks:
  - Program name
  - Subcommands
  - Arguments and flags
- Use the `clap` crate to parse arguments into strongly typed Rust structures.

Core pieces:
- `struct Cli` – root CLI structure:
  - Contains a `command: Command` field.
- `enum Command` – all possible subcommands:
  - For now: `Greet { name: String }`
- `fn parse() -> Cli` – wrapper that calls `Cli::parse()` from `clap`.

Effect:
- All `clap`-specific code is contained in this file.
- Other parts of the program work with plain Rust types (`Cli`, `Command`).

To add a new subcommand:
1. Add a new variant to `Command`.
2. Update `commands::dispatch` to handle it.
3. Implement its logic in `src/commands/<name>.rs`.

---

## 8. commands/ – Command Handlers

Folder: `src/commands/`

Contains:
- `mod.rs` – command dispatcher
- `greet.rs` – implementation of the `greet` command

### 8.1 mod.rs – Dispatch

File: `src/commands/mod.rs`

Responsibilities:
- Take a `Command` value from `cli.rs`.
- Match the variant.
- Call the correct handler function.

This keeps the routing logic in one place and separates it from the CLI definition and domain logic.

### 8.2 greet.rs – Greet Command

File: `src/commands/greet.rs`

Responsibilities:
- Implement the user-facing behavior of `greet`.

What it does:
1. Calls `domain::greeter::greet(&name)` to build a greeting string.
2. Prints the greeting.
3. Calls `infrastructure::cargo_api::cargo_version()`:
   - If successful, prints the Cargo version in use.
4. Returns `anyhow::Result<()>`.

This file “orchestrates” the domain logic and infrastructure:
- It does not know how greeting is constructed internally.
- It does not know how Cargo is called internally.
- It just glues them together.

---

## 9. domain/ – Business Logic

Folder: `src/domain/`

Contains:
- `mod.rs` – module declarations
- `greeter.rs` – logic for building greeting messages

### 9.1 domain/mod.rs

File: `src/domain/mod.rs`

Responsibilities:
- Declare submodules, for example:
  - `pub mod greeter;`

This makes `crate::domain::greeter` available.

### 9.2 greeter.rs

File: `src/domain/greeter.rs`

Responsibilities:
- Domain logic for creating greeting messages.

Key idea:
- This file should be **pure logic**:
  - No printing
  - No reading from disk
  - No calling external commands

This makes it easy to:
- Unit test
- Reuse in other frontends (e.g., GUI, web)

---

## 10. infrastructure/ – System and Cargo Integration

Folder: `src/infrastructure/`

Contains:
- `mod.rs` – module declarations
- `cargo_api.rs` – integration with Cargo command-line tool

### 10.1 infrastructure/mod.rs

File: `src/infrastructure/mod.rs`

Responsibilities:
- Declare submodules, for example:
  - `pub mod cargo_api;`

This makes `crate::infrastructure::cargo_api` available.

### 10.2 cargo_api.rs

File: `src/infrastructure/cargo_api.rs`

Responsibilities:
- Wrap calls to the `cargo` command-line tool.
- Provide a clean Rust API (functions) for the rest of the program.

Current function:
- `cargo_version() -> anyhow::Result<String>`:
  - Runs `cargo --version` using `std::process::Command`.
  - Checks if the command succeeded.
  - Returns the version string (trimmed).

This is where the “must have Cargo” requirement is enforced at runtime:
- If Cargo is not installed or not on PATH, this function will fail.

---

## 11. How To Add a New Command (Example)

Suppose you want a new command: `hello --loud`.

Steps:

1. **Update `cli.rs`**
   - Add a new variant to `Command`, e.g.:
     - `Hello { loud: bool }`
   - Add any necessary flags or options with `clap` attributes.

2. **Update `commands/mod.rs`**
   - In `dispatch`, match on `Command::Hello { loud }`.
   - Call a new function in a new module, e.g. `hello::run(loud)`.

3. **Create `src/commands/hello.rs`**
   - Implement the orchestration logic:
     - Possibly call domain functions.
     - Print results.
     - Use infrastructure functions as needed.

4. **(Optional) Add domain logic**
   - If the behavior is more than simple printing, create:
     - e.g. `src/domain/hello.rs`, declared in `domain/mod.rs`.

5. **(Optional) Add infrastructure**
   - If you need filesystem, DB, or external commands, add modules under:
     - `src/infrastructure/`.

This pattern keeps your project organized and scales as you add more features.

---

## 12. Summary

- The project is a clean template for a Cargo-based CLI.
- Responsibilities are clearly separated:
  - `main.rs` – entry point
  - `lib.rs` – connects CLI with commands
  - `cli.rs` – argument parsing and subcommands
  - `commands/` – orchestrate actions for each command
  - `domain/` – pure business logic
  - `infrastructure/` – system and Cargo interaction
- You can grow the project by:
  - Adding new commands to `Command` and `commands/`
  - Adding new domain logic to `domain/`
  - Adding new integrations to `infrastructure/`

Use this as a base to build a real expense tracker or any other Cargo-based CLI you want.

