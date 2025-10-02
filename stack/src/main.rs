use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let current_dir = env::current_dir().expect("Failed to get current directory");

    let mut languages = HashSet::new();
    let mut frameworks = HashSet::new();
    let mut build_tools = HashSet::new();
    let mut package_managers = HashSet::new();

    // Detect from specific files
    detect_from_files(&current_dir, &mut languages, &mut frameworks, &mut build_tools, &mut package_managers);

    // Convert to sorted vectors
    let mut languages: Vec<_> = languages.into_iter().collect();
    let mut frameworks: Vec<_> = frameworks.into_iter().collect();
    let mut build_tools: Vec<_> = build_tools.into_iter().collect();
    let mut package_managers: Vec<_> = package_managers.into_iter().collect();

    languages.sort();
    frameworks.sort();
    build_tools.sort();
    package_managers.sort();

    // JSON output
    println!("{{");
    println!("  \"languages\": [{}],", format_array(&languages));
    println!("  \"frameworks\": [{}],", format_array(&frameworks));
    println!("  \"build_tools\": [{}],", format_array(&build_tools));
    println!("  \"package_managers\": [{}]", format_array(&package_managers));
    println!("}}");
}

fn detect_from_files(
    dir: &Path,
    languages: &mut HashSet<String>,
    frameworks: &mut HashSet<String>,
    build_tools: &mut HashSet<String>,
    package_managers: &mut HashSet<String>,
) {
    // Check for specific config files
    let checks: [(&str, Option<&str>, Option<&str>, Option<&str>); 21] = [
        ("Cargo.toml", Some("Rust"), None, Some("Cargo")),
        ("package.json", Some("JavaScript/TypeScript"), None, Some("npm")),
        ("yarn.lock", None, None, Some("Yarn")),
        ("pnpm-lock.yaml", None, None, Some("pnpm")),
        ("go.mod", Some("Go"), None, Some("Go Modules")),
        ("requirements.txt", Some("Python"), None, Some("pip")),
        ("Pipfile", Some("Python"), None, Some("Pipenv")),
        ("poetry.lock", Some("Python"), None, Some("Poetry")),
        ("Gemfile", Some("Ruby"), None, Some("Bundler")),
        ("build.gradle", Some("Java/Kotlin"), None, Some("Gradle")),
        ("pom.xml", Some("Java"), None, Some("Maven")),
        ("Makefile", None, Some("Make"), None),
        ("CMakeLists.txt", Some("C/C++"), Some("CMake"), None),
        ("Package.swift", Some("Swift"), None, Some("Swift Package Manager")),
        ("composer.json", Some("PHP"), None, Some("Composer")),
        ("mix.exs", Some("Elixir"), None, Some("Mix")),
        (".csproj", Some("C#"), None, Some("NuGet")),
        ("build.sbt", Some("Scala"), None, Some("sbt")),
        ("Dockerfile", None, Some("Docker"), None),
        ("docker-compose.yml", None, Some("Docker Compose"), None),
        ("tsconfig.json", Some("TypeScript"), None, None),
    ];

    for (filename, lang, build, pkg) in checks {
        if file_exists(dir, filename) {
            if let Some(l) = lang {
                languages.insert(l.to_string());
            }
            if let Some(b) = build {
                build_tools.insert(b.to_string());
            }
            if let Some(p) = pkg {
                package_managers.insert(p.to_string());
            }
        }
    }

    // Detect frameworks from package.json
    if let Ok(package_json) = fs::read_to_string(dir.join("package.json")) {
        detect_js_frameworks(&package_json, frameworks);
    }

    // Detect frameworks from Cargo.toml
    if let Ok(cargo_toml) = fs::read_to_string(dir.join("Cargo.toml")) {
        detect_rust_frameworks(&cargo_toml, frameworks);
    }

    // Detect Python frameworks
    if let Ok(requirements) = fs::read_to_string(dir.join("requirements.txt")) {
        detect_python_frameworks(&requirements, frameworks);
    }
}

fn file_exists(dir: &Path, filename: &str) -> bool {
    if filename.ends_with(".csproj") {
        // Check for any .csproj file
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".csproj") {
                        return true;
                    }
                }
            }
        }
        false
    } else {
        dir.join(filename).exists()
    }
}

fn detect_js_frameworks(content: &str, frameworks: &mut HashSet<String>) {
    let framework_checks = [
        ("\"react\":", "React"),
        ("\"next\":", "Next.js"),
        ("\"vue\":", "Vue.js"),
        ("\"nuxt\":", "Nuxt.js"),
        ("\"angular\":", "Angular"),
        ("\"svelte\":", "Svelte"),
        ("\"express\":", "Express"),
        ("\"nestjs\":", "NestJS"),
        ("\"gatsby\":", "Gatsby"),
    ];

    for (pattern, framework) in framework_checks {
        if content.contains(pattern) {
            frameworks.insert(framework.to_string());
        }
    }
}

fn detect_rust_frameworks(content: &str, frameworks: &mut HashSet<String>) {
    let framework_checks = [
        ("actix-web", "Actix Web"),
        ("rocket", "Rocket"),
        ("axum", "Axum"),
        ("tokio", "Tokio"),
        ("async-std", "async-std"),
    ];

    for (pattern, framework) in framework_checks {
        if content.contains(pattern) {
            frameworks.insert(framework.to_string());
        }
    }
}

fn detect_python_frameworks(content: &str, frameworks: &mut HashSet<String>) {
    let framework_checks = [
        ("django", "Django"),
        ("flask", "Flask"),
        ("fastapi", "FastAPI"),
        ("tornado", "Tornado"),
        ("pyramid", "Pyramid"),
    ];

    for (pattern, framework) in framework_checks {
        if content.contains(pattern) {
            frameworks.insert(framework.to_string());
        }
    }
}

fn format_array(items: &[String]) -> String {
    items
        .iter()
        .map(|s| format!("\"{}\"", s))
        .collect::<Vec<_>>()
        .join(", ")
}
