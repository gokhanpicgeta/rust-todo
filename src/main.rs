use std::env;
use rust_todo::TodoList;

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
                eprintln!("Usage: todo add <text> [--due <date>]");
                std::process::exit(1);
            }
            let rest = &args[2..];
            let (text_parts, due_date) = if let Some(pos) = rest.iter().position(|a| a == "--due") {
                let text = rest[..pos].join(" ");
                let date = rest.get(pos + 1).map(|s| s.as_str());
                (text, date)
            } else {
                (rest.join(" "), None)
            };
            let id = list.add_with_due_date(&text_parts, due_date);
            match due_date {
                Some(d) => println!("Added item #{} (due: {})", id, d),
                None => println!("Added item #{}", id),
            }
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
        cmd => {
            eprintln!("Unknown command: {}", cmd);
            std::process::exit(1);
        }
    }
}
