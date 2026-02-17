use crate::models::TodoList;
use std::io::{self, Write};

fn prompt(prompt: &str) -> io::Result<String> {
    print!("{}", prompt);
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

fn parse_usize(input: &str) -> Option<usize> {
    input.parse::<usize>().ok()
}

fn display_menu() {
    println!("\n--- Menu ---");
    println!("1. Add Todo");
    println!("2. Complete Todo");
    println!("3. Remove Todo");
    println!("4. List Todos");
    println!("5. Exit");
    println!("----------------------");
}

fn display_todos(todo_list: &TodoList) {
    if todo_list.is_empty() {
        println!("\nNo todos yet!");
        return;
    }

    println!("\n--- Your Todos ---");
    for (i, todo) in todo_list.iter() {
        let status = if todo.completed { "✔" } else { " " };
        println!("{}: [{}] {}", i + 1, status, todo.description);
    }
    println!("------------------");
}

fn handle_add(todo_list: &mut TodoList) -> io::Result<()> {
    let description = prompt("Enter Todo description: ")?;

    if description.is_empty() {
        println!("Description cannot be empty!");
        return Ok(());
    }

    todo_list.add(description);
    println!("Todo added!");
    Ok(())
}

fn handle_complete(todo_list: &mut TodoList) -> io::Result<()> {
    if todo_list.is_empty() {
        println!("No todos to complete!");
        return Ok(());
    }

    display_todos(todo_list);

    let input = prompt("Enter the index of the Todo to be completed: ")?;

    let index = match parse_usize(&input) {
        Some(idx) if idx > 0 => idx - 1,
        _ => {
            println!("Invalid index!");
            return Ok(());
        }
    };

    if index < todo_list.len() {
        todo_list.complete(index);
        println!("Todo completed!");
    } else {
        println!("Invalid index!");
    }

    Ok(())
}

fn handle_remove(todo_list: &mut TodoList) -> io::Result<()> {
    if todo_list.is_empty() {
        println!("No todos to remove!");
        return Ok(());
    }

    display_todos(todo_list);

    let input = prompt("Enter the index of the Todo to be removed: ")?;

    let index = match parse_usize(&input) {
        Some(idx) if idx > 0 => idx - 1,
        _ => {
            println!("Invalid index!");
            return Ok(());
        }
    };

    if let Some(description) = todo_list.remove(index) {
        println!("Todo \"{}\" removed!", description);
    } else {
        println!("Invalid index!");
    }

    Ok(())
}

pub fn run() {
    let mut todo_list = TodoList::new();

    loop {
        display_menu();

        let choice = match prompt("Choose an option: ") {
            Ok(input) => input,
            Err(_) => {
                println!("Error reading input. Please try again.");
                continue;
            }
        };

        match choice.as_str() {
            "1" => {
                if let Err(_) = handle_add(&mut todo_list) {
                    println!("Error adding todo!");
                }
            }
            "2" => {
                if let Err(_) = handle_complete(&mut todo_list) {
                    println!("Error completing todo!");
                }
            }
            "3" => {
                if let Err(_) = handle_remove(&mut todo_list) {
                    println!("Error removing todo!");
                }
            }
            "4" => display_todos(&todo_list),
            "5" => {
                println!("Bye! 👋");
                break;
            }
            _ => println!("Invalid option, please try again."),
        }
    }
}
