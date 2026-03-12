# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust API demo project using the Axum framework with SQLite database.

## Common Commands

```bash
# Build the project
cargo build

# Run the project
cargo run

# Run in release mode
cargo run --release

# Check code (faster than build, no linking)
cargo check

# Format code
cargo fmt

# Lint with clippy
cargo clippy

# Run unit tests
cargo test

# Run a specific test
cargo test test_create_department
```

## Architecture

This is a Rust Axum API with:
- **Database Layer**: SQLite using rusqlite (in `src/db/repository.rs`)
- **Models**: Data structures in `src/db/models/`
- **Routes**: API endpoints in `src/routes/`
- **Error Handling**: Custom error types in `src/error.rs`
- **Logging**: API call logs saved to `data/logs/` directory

## Database

- SQLite database file: `data/api.db`
- Tables: `departments`, `users`
- Uses rusqlite with in-memory connection pooling via Arc<Mutex<Connection>>
