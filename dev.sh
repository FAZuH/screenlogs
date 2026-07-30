#!/bin/bash
# Development helper script
# Usage: ./dev.sh [command1] [command2] ...
#   commands: format | lint | test | docs | all | help
#   Multiple commands can be specified and will execute left to right

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
inf() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

scs() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

err() {
    echo -e "${RED}[ERROR]${NC} $1"
}

wrn() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

# Help function
show_help() {
    cat << EOF
Usage: ./dev.sh [command1] [command2] ...

Commands:
  format    - Format code with "uv run ruff format ."
  lint      - Run linter with "uv run ruff check --fix ."
  typecheck - Run type checker with "uv run mypy ."
  test      - Run tests with "uv run pytest"
  docs      - Compile Mermaid diagrams to images
  demo      - Build wheel, install into a scratch venv, run demo tape
  all       - Run format, lint, typecheck, and test in sequence
  help      - Show this help message

Multiple commands can be specified and will execute sequentially from left to right.

Examples:
  ./dev.sh format                  # Format code
  ./dev.sh lint                    # Run linter
  ./dev.sh test                    # Run tests
  ./dev.sh docs                    # Compile Mermaid diagrams
  ./dev.sh demo                    # Build wheel, install, and run demo tape
  ./dev.sh format lint             # Format then lint
  ./dev.sh all                     # Run format, lint, typecheck, and test

EOF
}

# Command implementations
cmd_format() {
    inf "Formatting code..."
    uv run ruff format .
    scs "Formatting completed"
}

cmd_lint() {
    inf "Linting code..."
    uv run ruff check --fix .
    scs "Linting completed"
}

cmd_typecheck() {
    inf "Type checking..."
    uv run mypy .
    scs "Type checking completed"
}

cmd_test() {
    inf "Running tests..."
    uv run pytest
    scs "Tests completed"
}

cmd_docs() {
    inf "Compiling Mermaid diagrams..."

    # Check if mmdc (Mermaid CLI) is installed
    if ! command -v mmdc &> /dev/null; then
        wrn "Mermaid CLI not found. Installing..."
        npm install -g @mermaid-js/mermaid-cli
    fi

    # Create output directory
    mkdir -p docs/diagrams

    # Compile each .mmd file to PNG
    inf "Processing .mmd diagram files..."

    for file in docs/diagrams/*.mmd; do
        if [ -f "$file" ]; then
            filename=$(basename "$file" .mmd)
            inf "Compiling $filename.mmd..."
            mmdc -i "$file" -o "docs/diagrams/${filename}.png" -b transparent -s 4 --width 3840 --height 2160
        fi
    done

    scs "Mermaid diagrams compiled to docs/diagrams/"
}

cmd_demo() {
    inf "Building wheel..."
    rm -rf dist
    uv build --wheel
    scs "Wheel build completed"

    inf "Creating scratch venv and installing wheel..."
    local venv_dir="/tmp/demo-venv"
    rm -rf "$venv_dir"
    uv venv "$venv_dir" > /dev/null
    uv pip install --python "$venv_dir/bin/python" dist/*.whl
    scs "Installed into $venv_dir"

    inf "Creating wrapper script..."
    local wrapper_dir="/tmp/demo-bin"
    mkdir -p "$wrapper_dir"
    cat > "$wrapper_dir/screenlogs" << SCRIPT
#!/bin/bash
exec $venv_dir/bin/screenlogs "\$@"
SCRIPT
    chmod +x "$wrapper_dir/screenlogs"
    export PATH="$wrapper_dir:$PATH"
    trap "rm -rf $wrapper_dir $venv_dir" EXIT
    scs "Wrapper created at $wrapper_dir/screenlogs"

    if ! command -v vhs &> /dev/null; then
        wrn "vhs not found. Install it: https://github.com/charmbracelet/vhs"
    fi

    inf "Running demo tape..."
    vhs scripts/demo.tape
    scs "Demo tape completed"
}

cmd_all() {
    inf "Running all tasks..."
    cmd_format
    cmd_lint
    cmd_typecheck
    cmd_test
    scs "All tasks completed"
}

# Execute a single command
execute_command() {
    local command="$1"

    case "$command" in
        format)
            cmd_format
            ;;
        lint)
            cmd_lint
            ;;
        typecheck)
            cmd_typecheck
            ;;
        test)
            cmd_test
            ;;
        docs)
            cmd_docs
            ;;
        demo)
            cmd_demo
            ;;
        all)
            cmd_all
            ;;
        help)
            show_help
            ;;
        *)
            err "Unknown command: $command"
            show_help
            exit 1
            ;;
    esac
}

# Main execution
if [ $# -eq 0 ]; then
    show_help
    exit 0
fi

# Execute each command sequentially
for command in "$@"; do
    execute_command "$command"
done
