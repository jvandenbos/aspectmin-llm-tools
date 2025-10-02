use std::env;
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: testfind <source_file>");
        eprintln!("Example: testfind src/user.rs");
        std::process::exit(1);
    }

    let source_file = &args[1];
    let source_path = Path::new(source_file);

    let candidates = find_test_files(source_path);

    // JSON output
    println!("{{");
    println!("  \"source\": \"{}\",", source_file.replace("\"", "\\\""));
    println!("  \"test_files\": [");

    for (i, candidate) in candidates.iter().enumerate() {
        if i > 0 {
            println!(",");
        }
        print!("    \"{}\"", candidate.display().to_string().replace("\"", "\\\""));
    }

    if !candidates.is_empty() {
        println!();
    }
    println!("  ]");
    println!("}}");
}

fn find_test_files(source_path: &Path) -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    let file_stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    let parent = source_path
        .parent()
        .unwrap_or_else(|| Path::new("."));

    // Pattern 1: Same directory with _test suffix (Go style)
    let test_same_dir = parent.join(format!("{}_test", file_stem));
    add_with_extensions(&mut candidates, &test_same_dir);

    // Pattern 2: test subdirectory
    let test_subdir = parent.join("test").join(file_stem);
    add_with_extensions(&mut candidates, &test_subdir);

    // Pattern 3: tests subdirectory (Rust style)
    let tests_subdir = parent.join("tests").join(file_stem);
    add_with_extensions(&mut candidates, &tests_subdir);

    // Pattern 4: __tests__ subdirectory (JavaScript/React style)
    let tests_dunder = parent.join("__tests__").join(file_stem);
    add_with_extensions(&mut candidates, &tests_dunder);

    // Pattern 5: .test or .spec suffix (JavaScript style)
    let test_dot = parent.join(format!("{}.test", file_stem));
    add_with_extensions(&mut candidates, &test_dot);

    let spec_dot = parent.join(format!("{}.spec", file_stem));
    add_with_extensions(&mut candidates, &spec_dot);

    // Pattern 6: Test prefix (Java style)
    let test_prefix = parent.join(format!("Test{}", file_stem));
    add_with_extensions(&mut candidates, &test_prefix);

    // Pattern 7: Root tests/ directory for src/ files
    if source_path.starts_with("src") {
        let relative = source_path.strip_prefix("src").unwrap_or(source_path);
        let root_tests = Path::new("tests").join(relative);
        if let Some(parent) = root_tests.parent() {
            let test_file = parent.join(file_stem);
            add_with_extensions(&mut candidates, &test_file);
        }
    }

    // Pattern 8: Parallel test/ directory for src/ files
    if source_path.starts_with("src") {
        let relative = source_path.strip_prefix("src").unwrap_or(source_path);
        let parallel_test = Path::new("test").join(relative);
        if let Some(parent) = parallel_test.parent() {
            let test_file = parent.join(file_stem);
            add_with_extensions(&mut candidates, &test_file);
        }
    }

    candidates
}

fn add_with_extensions(candidates: &mut Vec<PathBuf>, base: &Path) {
    let extensions = [
        "rs", "py", "js", "ts", "jsx", "tsx", "go", "java", "rb", "php",
        "swift", "kt", "c", "cpp", "cs",
    ];

    for ext in extensions {
        let path = base.with_extension(ext);
        if path.exists() {
            candidates.push(path);
        }
    }
}
