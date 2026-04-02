use std::env;
use rust_todo::TodoList;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut list = TodoList::new();

    if args.len() < 2 {
        eprintln!("Usage: todo <add|list|done|remove> [args]");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "add" => {
            if args.len() < 3 {
                eprintln!("Usage: todo add <text>");
                std::process::exit(1);
            }
            let text = args[2..].join(" ");
            let id = list.add(&text);
            println!("Added item #{}", id);
        }
        "list" => {
            println!("{}", list.display());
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
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: todo remove <number>");
                std::process::exit(1);
            }
            let n: usize = args[2].parse().unwrap_or(0);
            if list.remove(n) {
                println!("Removed item {}.", n);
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
