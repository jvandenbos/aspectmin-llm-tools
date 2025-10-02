use ignore::WalkBuilder;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let current_dir = env::current_dir().expect("Failed to get current directory");

    let mut stats = HashMap::new();
    let mut total_lines = 0u64;
    let mut total_files = 0u64;

    for result in WalkBuilder::new(&current_dir).build() {
        if let Ok(entry) = result {
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");

            let language = get_language(extension);
            if language.is_empty() {
                continue;
            }

            let line_count = count_lines(path);

            let lang_stats = stats.entry(language.to_string()).or_insert((0u64, 0u64));
            lang_stats.0 += 1; // file count
            lang_stats.1 += line_count; // line count

            total_files += 1;
            total_lines += line_count;
        }
    }

    // Sort languages by line count descending
    let mut languages: Vec<_> = stats.into_iter().collect();
    languages.sort_by(|a, b| b.1.1.cmp(&a.1.1));

    // JSON output
    println!("{{");
    println!("  \"total_files\": {},", total_files);
    println!("  \"total_lines\": {},", total_lines);
    println!("  \"languages\": [");

    for (i, (lang, (files, lines))) in languages.iter().enumerate() {
        if i > 0 {
            println!(",");
        }
        print!("    {{");
        print!("\"name\": \"{}\", ", lang);
        print!("\"files\": {}, ", files);
        print!("\"lines\": {}", lines);
        print!("}}");
    }

    if !languages.is_empty() {
        println!();
    }
    println!("  ]");
    println!("}}");
}

fn count_lines(path: &Path) -> u64 {
    match fs::read_to_string(path) {
        Ok(content) => content.lines().count() as u64,
        Err(_) => 0,
    }
}

fn get_language(ext: &str) -> &str {
    match ext {
        "rs" => "Rust",
        "py" => "Python",
        "js" => "JavaScript",
        "ts" => "TypeScript",
        "jsx" => "JavaScript",
        "tsx" => "TypeScript",
        "go" => "Go",
        "java" => "Java",
        "c" => "C",
        "cpp" | "cc" | "cxx" => "C++",
        "h" | "hpp" => "C/C++ Header",
        "cs" => "C#",
        "rb" => "Ruby",
        "php" => "PHP",
        "swift" => "Swift",
        "kt" => "Kotlin",
        "scala" => "Scala",
        "r" => "R",
        "m" => "Objective-C",
        "sh" => "Shell",
        "bash" => "Shell",
        "zsh" => "Shell",
        "pl" => "Perl",
        "lua" => "Lua",
        "vim" => "Vimscript",
        "sql" => "SQL",
        "html" => "HTML",
        "css" => "CSS",
        "scss" | "sass" => "SCSS",
        "xml" => "XML",
        "json" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "md" => "Markdown",
        "txt" => "Text",
        _ => "",
    }
}
