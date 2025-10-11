#!/bin/bash

ORIGIN_FOLDER="../target/nextest/ci"
ALLURE_RESULTS="../allure/allure-results"
ALLURE_HISTORY="../allure/allure-history/"
ALLURE_RESULTS_HISTORY="$ALLURE_RESULTS/history/"
ALLURE_REPORT="../allure/allure-report"
ALLURE_REPORT_HISTORY="$ALLURE_REPORT/history"

declare -a JUNIT_FILES=()
declare -a TEST_TYPES=("unit" "integration" "e2e")

run_tests() {
    local test_type=$1
    local package=$2
    local test_name_filter=$3
    
    echo "Running $test_type tests..."
    
    cargo nextest run --package "$package" --tests --test-threads 2 --profile ci -- "$test_name_filter"
    
    local junit_file="$ORIGIN_FOLDER/junit_${test_type}.xml"
    
    if [ -f "$ORIGIN_FOLDER/junit.xml" ]; then
        mv "$ORIGIN_FOLDER/junit.xml" "$junit_file"
        JUNIT_FILES+=("$junit_file")
        echo "Saved $test_type tests to $junit_file"
    else
        echo "Warning: No test results found for $test_type tests"
    fi

    # JUNIT_FILES+=("$junit_file")
}

run_tests "unit" "tests" "unit_tests"
run_tests "integration" "tests" "integration_tests" 
run_tests "e2e" "tests" "e2e_tests"

MERGED_JUNIT="$ORIGIN_FOLDER/junit_merged.xml"

if [ ${#JUNIT_FILES[@]} -ge 0 ]; then
    echo "Merging junit files: ${JUNIT_FILES[*]}"
    
    ./merge_junit.py "${JUNIT_FILES[@]}" "$MERGED_JUNIT"
    
    ./convert.py "$MERGED_JUNIT" "$ALLURE_RESULTS/junit.xml"
    
    # rm -f "$MERGED_JUNIT"
    # for junit_file in "${JUNIT_FILES[@]}"; do
    #     rm -f "$junit_file"
    # done"
    # for junit_file in "${JUNIT_FILES[@]}"; do
    #     rm -f "$junit_file"
    # done
else
    echo "Error: No test results found!"
    exit 1
fi

cp -r "$ALLURE_HISTORY" "$ALLURE_RESULTS_HISTORY"
allure generate "$ALLURE_RESULTS" -o "$ALLURE_REPORT" --clean
if [ -d "$ALLURE_REPORT_HISTORY" ]; then
    cp -r "$ALLURE_REPORT_HISTORY" "$ALLURE_RESULTS/"
fi
allure open "$ALLURE_REPORT"