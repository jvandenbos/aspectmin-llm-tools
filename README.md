# Aspectmin LLM Tools

CLI tools specifically designed to help AI coding assistants (like Claude Code) work faster and more effectively.

## 🎯 Purpose

These tools provide machine-readable output optimized for LLMs to:
- Understand project structure quickly
- Search code efficiently
- Analyze dependencies
- Generate documentation
- Find and run tests

All tools output JSON by default for easy parsing.

## 📦 Planned Tools

### Code Understanding (Priority 1)
- **treemap** - Project structure with file sizes and types
- **codebase** - Quick statistics (LOC, languages, file counts)
- **funclist** - List all functions/classes in files
- **depgraph** - Show dependency relationships
- **stack** - Detect tech stack (languages, frameworks, build tools)

### Search & Analysis (Priority 2)
- **quickgrep** - Smart code search with context
- **refs** - Find all references to a symbol
- **apimap** - Map all API endpoints in project
- **unused** - Find unused code/imports

### Git & Changes (Priority 3)
- **gitdiff** - Enhanced diff with stats (JSON output)
- **gitfiles** - List files changed in current branch
- **blame** - Smart git blame with aggregated stats

### Testing (Priority 4)
- **testfind** - Locate test files for a given source file
- **testrun** - Run specific tests by pattern
- **coverage** - Quick coverage summary

### Documentation (Priority 5)
- **readme** - Generate README outline from code structure
- **changelog** - Smart changelog from commit history

## 🚀 Installation

```bash
# Build all tools
./build-all.sh

# Install to ~/bin/aspectmin-llm
./install.sh

# Add to PATH
export PATH="$HOME/bin/aspectmin-llm:$PATH"
```

## 🔧 Design Principles

1. **JSON First** - All output is JSON by default (--human for human-readable)
2. **Fast** - Built in Rust for speed
3. **Smart Defaults** - Respect .gitignore, skip common noise
4. **Composable** - Pipe output between tools
5. **LLM-Optimized** - Structured data that's easy for AI to parse

## 📝 Example Usage

```bash
# Get project structure
treemap --json

# Find where a function is used
refs --json myFunction

# Get test file for source
testfind src/user.rs

# Analyze what changed
gitdiff --json --stats

# Detect project stack
stack --json
```

## 🤝 Relationship to aspectmin-tools

This is a companion suite to [aspectmin-tools](https://github.com/aspectmin/aspectmin-tools).

**aspectmin-tools**: General macOS utilities (portfind, procmem, etc.)
**aspectmin-llm-tools**: Code analysis tools for AI assistants

## 📄 License

MIT License

## 🙏 Credits

Built for AI-assisted development workflows.

Generated with [Claude Code](https://claude.com/claude-code)
