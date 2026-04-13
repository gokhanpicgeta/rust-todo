use std::env;
use rust_todo::{Priority, TodoList};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut list = TodoList::new();

    if args.len() < 2 {
        eprintln!("Usage: todo <add|list|done> [args]");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "add" => {
            if args.len() < 3 {
                eprintln!("Usage: todo add [--priority high|medium|low] <text>");
                std::process::exit(1);
            }
            let mut priority = Priority::Medium;
            let mut text_args = &args[2..];
            if text_args.len() >= 2 && text_args[0] == "--priority" {
                if let Ok(p) = text_args[1].parse::<Priority>() {
                    priority = p;
                    text_args = &text_args[2..];
                } else {
                    eprintln!("Invalid priority: {}. Use high, medium, or low.", text_args[1]);
                    std::process::exit(1);
                }
            }
            if text_args.is_empty() {
                eprintln!("Usage: todo add [--priority high|medium|low] <text>");
                std::process::exit(1);
            }
            let text = text_args.join(" ");
            let id = list.add_with_priority(&text, priority);
            println!("Added item #{}", id);
        }
        "list" => {
            let priority_filter = if args.len() >= 4 && args[2] == "--priority" {
                match args[3].parse::<Priority>() {
                    Ok(p) => Some(p),
                    Err(_) => {
                        eprintln!("Invalid priority: {}. Use high, medium, or low.", args[3]);
                        std::process::exit(1);
                    }
                }
            } else {
                None
            };
            println!("{}", list.display_filtered(priority_filter));
        }
        "done" => {
            if args.len() < 3 {
                eprintln!("Usage: todo done <number>");
                std::process::exit(1);
            }
            let n: usize = args[2].parse().unwrap_or(0);
            if list.mark_done(n) {
                println!("Marked item {} as done.", n);
            } else {
                eprintln!("Item {} not found.", n);
            }
        }
        cmd => {
            eprintln!("Unknown command: {}", cmd);
            std::process::exit(1);
        }
    }
}
