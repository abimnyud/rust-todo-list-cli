# Rust Todo List CLI

A simple command-line todo list application built with Rust. Created as a learning project to demonstrate Rust's capabilities for building CLI applications.

## Features

- **Add Todos**: Create new todo items with custom descriptions
- **Complete Todos**: Mark todos as completed with a visual indicator
- **Remove Todos**: Delete todos you no longer need
- **List Todos**: View all your todos with their completion status
- **Interactive Menu**: Simple text-based interface

## Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)

### Building from Source

1. Clone the repository or navigate to the project directory:
```rust-todo-list-cli/
git clone <repository-url>
cd rust-todo-list-cli
```

2. Build the project using Cargo:
```rust-todo-list-cli/
cargo build --release
```

3. The compiled binary will be available at `target/release/rust-todo-list-cli`

## Usage

### Running the Application

Run the application using Cargo:

```rust-todo-list-cli/
cargo run
```

### Interactive Menu

Once the application starts, you'll see an interactive menu:

```text
--- Menu ---
1. Add Todo
2. Complete Todo
3. Remove Todo
4. List Todos
5. Exit
----------------------
Choose an option: 
```

### Examples

#### Adding a Todo

```text
Choose an option: 1
Enter Todo description: Buy groceries
Todo added!
```

#### Listing Todos

```text
Choose an option: 4

--- Your Todos ---
1: [ ] Buy groceries
2: [ ] Complete project
3: [✔] Read documentation
------------------
```

#### Completing a Todo

```text
Choose an option: 2

--- Your Todos ---
1: [ ] Buy groceries
2: [ ] Complete project
3: [✔] Read documentation
------------------

Enter the index of the Todo to be completed: 1
Todo completed!
```

#### Removing a Todo

```text
Choose an option: 3

--- Your Todos ---
1: [✔] Buy groceries
2: [ ] Complete project
------------------

Enter the index of the Todo to be removed: 2
Todo "Complete project" removed!
```

## Project Structure

```text
rust-todo-list-cli/
├── Cargo.toml           # Project configuration and dependencies
├── Cargo.lock           # Lock file for exact dependency versions
├── .gitignore           # Git ignore rules
├── README.md            # This file
├── src/
│   ├── main.rs          # Application entry point
│   ├── ui.rs            # User interface and interaction logic
│   └── models/
│       ├── mod.rs       # Module exports
│       ├── todo.rs      # Todo struct definition
│       └── todo_list.rs # TodoList implementation
└── target/              # Build artifacts (generated)
```

### Module Overview

- **`main.rs`**: Entry point that initializes and runs the application
- **`ui.rs`**: Handles all user interface logic, including menu display and user input processing
- **`models/mod.rs`**: Exports the public API for the models module
- **`models/todo.rs`**: Defines the `Todo` struct with description and completion status
- **`models/todo_list.rs`**: Implements `TodoList` with CRUD operations for managing todos

## Technical Details

- **Language**: Rust
- **Dependencies**: None (uses only standard library)
- **Input/Output**: Standard I/O for terminal interaction
- **Data Storage**: In-memory (todos are lost when the application exits)
