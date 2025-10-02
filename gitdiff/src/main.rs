use std::env;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();

    // Parse arguments
    let mut show_stats = false;
    let mut git_args = Vec::new();

    for arg in args.iter().skip(1) {
        if arg == "--stats" {
            show_stats = true;
        } else {
            git_args.push(arg.as_str());
        }
    }

    // Run git diff
    let output = Command::new("git")
        .arg("diff")
        .arg("--numstat")
        .args(&git_args)
        .output()
        .expect("Failed to execute git diff");

    let stdout = String::from_utf8_lossy(&output.stdout);

    if !show_stats {
        // Just show the regular diff
        let regular_output = Command::new("git")
            .arg("diff")
            .args(&git_args)
            .output()
            .expect("Failed to execute git diff");

        print!("{}", String::from_utf8_lossy(&regular_output.stdout));
        return;
    }

    // Parse numstat output for statistics
    let mut total_additions = 0u64;
    let mut total_deletions = 0u64;
    let mut files_changed = 0u64;
    let mut file_details = Vec::new();

    for line in stdout.lines() {
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }

        let additions = parts[0].parse::<u64>().unwrap_or(0);
        let deletions = parts[1].parse::<u64>().unwrap_or(0);
        let file = parts[2..].join(" ");

        total_additions += additions;
        total_deletions += deletions;
        files_changed += 1;

        file_details.push((file, additions, deletions));
    }

    // JSON output
    println!("{{");
    println!("  \"files_changed\": {},", files_changed);
    println!("  \"total_additions\": {},", total_additions);
    println!("  \"total_deletions\": {},", total_deletions);
    println!("  \"files\": [");

    for (i, (file, additions, deletions)) in file_details.iter().enumerate() {
        if i > 0 {
            println!(",");
        }
        print!("    {{");
        print!("\"file\": \"{}\", ", file.replace("\"", "\\\""));
        print!("\"additions\": {}, ", additions);
        print!("\"deletions\": {}", deletions);
        print!("}}");
    }

    if !file_details.is_empty() {
        println!();
    }
    println!("  ]");
    println!("}}");
}
