use ignore::WalkBuilder;
use std::env;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    let current_dir = env::current_dir().expect("Failed to get current directory");

    let max_depth = if args.len() > 1 && args[1].parse::<usize>().is_ok() {
        args[1].parse::<usize>().unwrap()
    } else {
        5
    };

    let mut entries = Vec::new();

    for result in WalkBuilder::new(&current_dir)
        .max_depth(Some(max_depth))
        .build()
    {
        if let Ok(entry) = result {
            let path = entry.path();
            let relative_path = path.strip_prefix(&current_dir)
                .unwrap_or(path)
                .to_string_lossy()
                .to_string();

            if relative_path.is_empty() {
                continue;
            }

            let metadata = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };

            let size = if metadata.is_file() {
                metadata.len()
            } else {
                0
            };

            let file_type = if metadata.is_dir() {
                "directory"
            } else if metadata.is_symlink() {
                "symlink"
            } else {
                "file"
            };

            let extension = if metadata.is_file() {
                Path::new(&relative_path)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_string()
            } else {
                String::new()
            };

            entries.push((relative_path, size, file_type, extension));
        }
    }

    // JSON output
    println!("[");
    for (i, (path, size, file_type, ext)) in entries.iter().enumerate() {
        if i > 0 {
            println!(",");
        }
        print!("  {{");
        print!("\"path\":\"{}\",", path.replace("\"", "\\\""));
        print!("\"size\":{},", size);
        print!("\"type\":\"{}\"", file_type);
        if !ext.is_empty() {
            print!(",\"extension\":\"{}\"", ext);
        }
        print!("}}");
    }
    if !entries.is_empty() {
        println!();
    }
    println!("]");
}
