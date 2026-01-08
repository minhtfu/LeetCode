#!/bin/bash

if [ "$#" -ne 2 ]; then
    echo "Usage: $0 <language> <problem_number>"
    echo "Example: $0 rust 1"
    exit 1
fi

LANG="$1"
NUM="$2"

case "$LANG" in
    rust)
        RUST_DIR="rust"
        BIN_FILE="$RUST_DIR/src/bin/${NUM}.rs"
        if [ ! -f "$BIN_FILE" ]; then
            echo "Rust file $BIN_FILE not found."
            exit 1
        fi
        (cd "$RUST_DIR" && cargo run --bin "$NUM")
        ;;
    python|py)
        FILE="python/${NUM}.py"
        if [ ! -f "$FILE" ]; then
            echo "Python file $FILE not found."
            exit 1
        fi
        python3 "$FILE"
        ;;
    c)
        FILE="c/${NUM}.c"
        if [ ! -f "$FILE" ]; then
            echo "C file $FILE not found."
            exit 1
        fi
        gcc "$FILE" -o /tmp/leetcode_c_run && /tmp/leetcode_c_run
        ;;
    typescript|ts)
        FILE="typescript/${NUM}.ts"
        if [ ! -f "$FILE" ]; then
            echo "TypeScript file $FILE not found."
            exit 1
        fi
        bun run "$FILE"
        ;;
    *)
        echo "Unsupported language: $LANG"
        exit 1
        ;;
esac
