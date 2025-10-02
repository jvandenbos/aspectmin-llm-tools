use regex::Regex;
use std::env;
use std::fs;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: funclist <file>");
        eprintln!("Example: funclist src/main.rs");
        std::process::exit(1);
    }

    let file_path = Path::new(&args[1]);

    if !file_path.exists() {
        eprintln!("File not found: {}", args[1]);
        std::process::exit(1);
    }

    let extension = file_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    let patterns = get_patterns_for_language(extension);

    let mut functions = Vec::new();

    if let Ok(file) = fs::File::open(file_path) {
        let reader = io::BufReader::new(file);

        for (line_num, line_result) in reader.lines().enumerate() {
            if let Ok(line) = line_result {
                for (pattern, kind) in &patterns {
                    if let Some(caps) = pattern.captures(&line) {
                        if let Some(name) = caps.get(1) {
                            functions.push((
                                kind.to_string(),
                                name.as_str().to_string(),
                                line_num + 1,
                                line.trim().to_string(),
                            ));
                        }
                    }
                }
            }
        }
    }

    // JSON output
    println!("{{");
    println!("  \"file\": \"{}\",", args[1].replace("\"", "\\\""));
    println!("  \"functions\": [");

    for (i, (kind, name, line_num, content)) in functions.iter().enumerate() {
        if i > 0 {
            println!(",");
        }
        print!("    {{");
        print!("\"type\": \"{}\", ", kind);
        print!("\"name\": \"{}\", ", name.replace("\"", "\\\""));
        print!("\"line\": {}, ", line_num);
        print!("\"content\": \"{}\"", content.replace("\"", "\\\"").replace("\n", "\\n"));
        print!("}}");
    }

    if !functions.is_empty() {
        println!();
    }
    println!("  ]");
    println!("}}");
}

fn get_patterns_for_language(ext: &str) -> Vec<(Regex, &'static str)> {
    match ext {
        "rs" => vec![
            (Regex::new(r"^\s*fn\s+(\w+)").unwrap(), "function"),
            (Regex::new(r"^\s*pub\s+fn\s+(\w+)").unwrap(), "function"),
            (Regex::new(r"^\s*struct\s+(\w+)").unwrap(), "struct"),
            (Regex::new(r"^\s*pub\s+struct\s+(\w+)").unwrap(), "struct"),
            (Regex::new(r"^\s*enum\s+(\w+)").unwrap(), "enum"),
            (Regex::new(r"^\s*pub\s+enum\s+(\w+)").unwrap(), "enum"),
            (Regex::new(r"^\s*trait\s+(\w+)").unwrap(), "trait"),
            (Regex::new(r"^\s*pub\s+trait\s+(\w+)").unwrap(), "trait"),
        ],
        "py" => vec![
            (Regex::new(r"^\s*def\s+(\w+)").unwrap(), "function"),
            (Regex::new(r"^\s*class\s+(\w+)").unwrap(), "class"),
            (Regex::new(r"^\s*async\s+def\s+(\w+)").unwrap(), "async_function"),
        ],
        "js" | "jsx" | "ts" | "tsx" => vec![
            (Regex::new(r"^\s*function\s+(\w+)").unwrap(), "function"),
            (Regex::new(r"^\s*const\s+(\w+)\s*=\s*\([^)]*\)\s*=>").unwrap(), "arrow_function"),
            (Regex::new(r"^\s*export\s+function\s+(\w+)").unwrap(), "function"),
            (Regex::new(r"^\s*class\s+(\w+)").unwrap(), "class"),
            (Regex::new(r"^\s*export\s+class\s+(\w+)").unwrap(), "class"),
            (Regex::new(r"^\s*async\s+function\s+(\w+)").unwrap(), "async_function"),
        ],
        "go" => vec![
            (Regex::new(r"^\s*func\s+(\w+)").unwrap(), "function"),
            (Regex::new(r"^\s*func\s+\([^)]+\)\s+(\w+)").unwrap(), "method"),
            (Regex::new(r"^\s*type\s+(\w+)\s+struct").unwrap(), "struct"),
            (Regex::new(r"^\s*type\s+(\w+)\s+interface").unwrap(), "interface"),
        ],
        "java" | "kt" | "scala" => vec![
            (Regex::new(r"^\s*public\s+\w+\s+(\w+)\s*\(").unwrap(), "method"),
            (Regex::new(r"^\s*private\s+\w+\s+(\w+)\s*\(").unwrap(), "method"),
            (Regex::new(r"^\s*class\s+(\w+)").unwrap(), "class"),
            (Regex::new(r"^\s*interface\s+(\w+)").unwrap(), "interface"),
        ],
        "c" | "cpp" | "h" | "hpp" => vec![
            (Regex::new(r"^\s*\w+\s+(\w+)\s*\([^)]*\)\s*\{").unwrap(), "function"),
            (Regex::new(r"^\s*class\s+(\w+)").unwrap(), "class"),
            (Regex::new(r"^\s*struct\s+(\w+)").unwrap(), "struct"),
        ],
        "rb" => vec![
            (Regex::new(r"^\s*def\s+(\w+)").unwrap(), "method"),
            (Regex::new(r"^\s*class\s+(\w+)").unwrap(), "class"),
            (Regex::new(r"^\s*module\s+(\w+)").unwrap(), "module"),
        ],
        "swift" => vec![
            (Regex::new(r"^\s*func\s+(\w+)").unwrap(), "function"),
            (Regex::new(r"^\s*class\s+(\w+)").unwrap(), "class"),
            (Regex::new(r"^\s*struct\s+(\w+)").unwrap(), "struct"),
            (Regex::new(r"^\s*protocol\s+(\w+)").unwrap(), "protocol"),
        ],
        _ => vec![],
    }
}
