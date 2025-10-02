use ignore::WalkBuilder;
use regex::Regex;
use std::env;
use std::fs;
use std::io::{self, BufRead};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: refs <symbol> [path]");
        eprintln!("Example: refs myFunction src/");
        std::process::exit(1);
    }

    let symbol = &args[1];
    let search_path = if args.len() > 2 {
        &args[2]
    } else {
        "."
    };

    // Build regex pattern to match the symbol with word boundaries
    let pattern = format!(r"\b{}\b", regex::escape(symbol));
    let re = match Regex::new(&pattern) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Invalid pattern: {}", e);
            std::process::exit(1);
        }
    };

    let mut results = Vec::new();

    for result in WalkBuilder::new(search_path).build() {
        if let Ok(entry) = result {
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            // Only search code files
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_string_lossy();
                if !matches!(
                    ext_str.as_ref(),
                    "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "go" | "java" | "c" | "cpp" | "h" | "hpp" | "cs" | "rb" | "php" | "swift" | "kt" | "scala" | "m" | "sh" | "bash" | "zsh"
                ) {
                    continue;
                }
            } else {
                continue;
            }

            if let Ok(file) = fs::File::open(path) {
                let reader = io::BufReader::new(file);

                for (line_num, line_result) in reader.lines().enumerate() {
                    if let Ok(line) = line_result {
                        if re.is_match(&line) {
                            results.push((
                                path.display().to_string(),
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
    println!("  \"symbol\": \"{}\",", symbol.replace("\"", "\\\""));
    println!("  \"references\": [");

    for (i, (file, line_num, content)) in results.iter().enumerate() {
        if i > 0 {
            println!(",");
        }
        print!("    {{");
        print!("\"file\": \"{}\", ", file.replace("\"", "\\\""));
        print!("\"line\": {}, ", line_num);
        print!("\"content\": \"{}\"", content.replace("\"", "\\\"").replace("\n", "\\n"));
        print!("}}");
    }

    if !results.is_empty() {
        println!();
    }
    println!("  ]");
    println!("}}");
}
