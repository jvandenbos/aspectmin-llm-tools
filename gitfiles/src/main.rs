use std::env;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();

    // Get the base branch (default: main/master)
    let base_branch = if args.len() > 1 {
        &args[1]
    } else {
        // Try to detect main or master
        let output = Command::new("git")
            .arg("rev-parse")
            .arg("--verify")
            .arg("main")
            .output();

        if output.is_ok() && output.unwrap().status.success() {
            "main"
        } else {
            "master"
        }
    };

    // Get current branch
    let current_branch_output = Command::new("git")
        .arg("rev-parse")
        .arg("--abbrev-ref")
        .arg("HEAD")
        .output()
        .expect("Failed to get current branch");

    let current_branch = String::from_utf8_lossy(&current_branch_output.stdout)
        .trim()
        .to_string();

    // Get list of changed files
    let output = Command::new("git")
        .arg("diff")
        .arg("--name-only")
        .arg(format!("{}...HEAD", base_branch))
        .output()
        .expect("Failed to execute git diff");

    let files: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|s| s.to_string())
        .collect();

    // JSON output
    println!("{{");
    println!("  \"current_branch\": \"{}\",", current_branch.replace("\"", "\\\""));
    println!("  \"base_branch\": \"{}\",", base_branch);
    println!("  \"files\": [");

    for (i, file) in files.iter().enumerate() {
        if i > 0 {
            println!(",");
        }
        print!("    \"{}\"", file.replace("\"", "\\\""));
    }

    if !files.is_empty() {
        println!();
    }
    println!("  ]");
    println!("}}");
}
