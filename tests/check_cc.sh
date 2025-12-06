#!/bin/bash

set -euo pipefail

cd ..

IGNORE_FILE="tests/.cc_ignore"
OUTPUT_DIR="cc_analysis_results"
TEMP_OUTPUT_FILE="${OUTPUT_DIR}/high_cc_functions.txt"
FILTERED_OUTPUT=".cc_filtered_output.txt"
CC_THRESHOLD=10
HSD_THRESHOLD=35

IGNORE_PATTERNS=()
if [ -f "$IGNORE_FILE" ]; then
    echo "Reading ignore patterns from $IGNORE_FILE"
    while IFS= read -r line || [ -n "$line" ]; do
        line_clean="${line%%#*}"
        line_clean=$(echo "$line_clean" | xargs)
        if [ -n "$line_clean" ]; then
            IGNORE_PATTERNS+=("$line_clean")
        fi
    done < "$IGNORE_FILE"
    
    if [ ${#IGNORE_PATTERNS[@]} -gt 0 ]; then
        echo "  Loaded ${#IGNORE_PATTERNS[@]} patterns:"
        for pattern in "${IGNORE_PATTERNS[@]}"; do
            echo "    - $pattern"
        done
    else
        echo "  No ignore patterns found"
    fi
fi
echo ""

should_ignore() {
    local function_path="$1"
    
    for pattern in "${IGNORE_PATTERNS[@]}"; do
        regex_pattern=$(echo "$pattern" | 
            sed 's/\*/.*/g' |
            sed 's/\[/\\[/g; s/\]/\\]/g' |
            sed 's/(/\\(/g; s/)/\\)/g')
        
        if [[ "$function_path" =~ ^$regex_pattern$ ]]; then
            return 0
        fi
    done
    
    return 1
}

mkdir -p "$OUTPUT_DIR"
> "$TEMP_OUTPUT_FILE"
> "$FILTERED_OUTPUT"

MEMBERS=()

if command -v cargo >/dev/null 2>&1; then
    if command -v jq >/dev/null 2>&1; then
        while IFS= read -r member; do
            member_name=$(basename "$member" | cut -d'#' -f1)
            MEMBERS+=("$member_name")
        done < <(cargo metadata --format-version 1 --no-deps 2>/dev/null | 
                 jq -r '.workspace_members[]' 2>/dev/null || true)
    fi
fi

if [ ${#MEMBERS[@]} -eq 0 ]; then
    echo "  Failed to parse Cargo.toml"
fi
# MEMBERS=("domain" "application" "infrastructure" "axum_server" "bdd" "tests" "server_common")

echo "Found ${#MEMBERS[@]} members: ${MEMBERS[*]}"
echo ""
# MEMBERS=("server_common")


for MEMBER in "${MEMBERS[@]}"; do
    if [ ! -d "$MEMBER" ]; then
        echo "  Warning: Directory '$MEMBER' does not exist, skipping"
        continue
    fi
    echo "member: $MEMBER"
    
    OUTPUT_DIR="${MEMBER}_rca_output"
    
    mkdir -p "$OUTPUT_DIR"

    rust-code-analysis-cli -m -p "$MEMBER"/ -O json -o "$OUTPUT_DIR"/

    echo "analyzed: $MEMBER"
    
    find "$OUTPUT_DIR" -name "*.json" -type f | while read -r JSON_FILE; do
        jq -r --arg member "$MEMBER" '
def traverse($path; $obj):
    if $obj.kind == "function"
        and ($obj.metrics.cyclomatic.max and $obj.metrics.cyclomatic.max >= '$CC_THRESHOLD'
             or $obj.metrics.halstead.difficulty and $obj.metrics.halstead.difficulty >= '$HSD_THRESHOLD') then
        "\($member)\t\(if $path == "" then $obj.name else "\($path)::\($obj.name)" end)\t\($obj.start_line)\t\($obj.end_line)\t\($obj.metrics.cyclomatic)\t\($obj.metrics.halstead)"
    else
        empty
    end,
    ($obj.spaces[]? | traverse(if $path == "" then $obj.name else "\($path)::\($obj.name)" end; .));
traverse(""; .)
' "$JSON_FILE" >> "$TEMP_OUTPUT_FILE" 2>/dev/null || true
    done

    rm -r "$OUTPUT_DIR"
done

echo ""
echo "Filtering out ignored functions"
TOTAL_COUNT=0
IGNORED_COUNT=0

if [ -s "$TEMP_OUTPUT_FILE" ]; then
    while IFS= read -r line; do
        TOTAL_COUNT=$((TOTAL_COUNT + 1))
        
        full_function_path=$(echo "$line" | cut -f2)
        # echo "line: $line"
        # echo "full_function_path: $full_function_path"
        
        if should_ignore "$full_function_path"; then
            IGNORED_COUNT=$((IGNORED_COUNT + 1))
            echo "  Ignored: $full_function_path"
        else
            echo "$line" >> "$FILTERED_OUTPUT"
        fi
    done < "$TEMP_OUTPUT_FILE"
    
    echo "  Filtered: $IGNORED_COUNT of $TOTAL_COUNT functions ignored"
else
    echo "  No functions found to filter"
fi

if [ -s "$FILTERED_OUTPUT" ]; then
    echo "Found functions with cyclic complexity >= $CC_THRESHOLD or Halstead difficulty >= $HSD_THRESHOLD:"
    echo "========================================"
    cat "$FILTERED_OUTPUT"
    echo "========================================"
    rm -f "$TEMP_OUTPUT_FILE"
    rm -f "$FILTERED_OUTPUT"
    exit 1
else
    echo "No sus functions found"
    rm -f "$TEMP_OUTPUT_FILE"
    rm -f "$FILTERED_OUTPUT"
    exit 0
fi