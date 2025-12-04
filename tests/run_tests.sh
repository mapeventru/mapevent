#!/bin/bash

ORIGIN_FOLDER="../target/nextest/ci"
ALLURE_RESULTS="../allure/allure-results"
ALLURE_HISTORY="../allure/allure-history/"
ALLURE_RESULTS_HISTORY="$ALLURE_RESULTS/history/"
ALLURE_REPORT="../allure/allure-report"
ALLURE_REPORT_HISTORY="$ALLURE_REPORT/history"
E2E_RESULTS_DIR="../target/nextest/ci"  # Directory for E2E XML files

# Create directories if they don't exist
mkdir -p "$ORIGIN_FOLDER"
mkdir -p "$E2E_RESULTS_DIR"

declare -a JUNIT_FILES=()
declare -a TEST_TYPES=("unit" "integration" "e2e")

run_tests() {
    local test_type=$1
    local package=$2
    local test_name_filter=$3
    
    echo "Running $test_type tests..."
    ret_code=0

    if [ "$test_type" = "e2e" ]; then
        # Run E2E tests and save individual XML files
        cd ..
        # cargo run --bin bdd --release
        # ret_code=$?
        cd tests
        
        # Move all E2E XML files to the results directory
        # find . -name "*_e2e.xml" -exec mv {} "$E2E_RESULTS_DIR/" \;
        find . -name "*_e2e.xml" -exec cp {} "$E2E_RESULTS_DIR/" \;
        
        # Create a merged E2E JUnit file from all individual E2E files
        if [ -d "$E2E_RESULTS_DIR" ] && [ "$(ls -A $E2E_RESULTS_DIR/*_e2e.xml 2>/dev/null)" ]; then
            ./merge_e2e_xml.py "$E2E_RESULTS_DIR" "$ORIGIN_FOLDER/junit_e2e.xml"
            JUNIT_FILES+=("$ORIGIN_FOLDER/junit_e2e.xml")
            echo "Saved merged E2E tests to $ORIGIN_FOLDER/junit_e2e.xml"
        else
            echo "Warning: No E2E test results found"
        fi
    else
        Run unit/integration tests
        # cargo nextest run --release --package "$package" --tests --test-threads 2 --profile ci -- "$test_name_filter"
        ret_code=$?
        
        local junit_file="$ORIGIN_FOLDER/junit_${test_type}.xml"
        
        if [ -f "$ORIGIN_FOLDER/junit.xml" ]; then
            # mv "$ORIGIN_FOLDER/junit.xml" "$junit_file"
            cp "$ORIGIN_FOLDER/junit.xml" "$junit_file"
            JUNIT_FILES+=("$junit_file")
            echo "Saved $test_type tests to $junit_file"
        else
            echo "Warning: No test results found for $test_type tests"
        fi
    fi
    return $ret_code
}

run_tests "unit" "tests" "unit_tests"
run_tests "integration" "tests" "integration_tests"
run_tests "e2e" "e2e" "e2e_tests"

MERGED_JUNIT="$ORIGIN_FOLDER/junit_merged.xml"

if [ ${#JUNIT_FILES[@]} -gt 0 ]; then
    echo "Merging junit files: ${JUNIT_FILES[*]}"
    
    ./merge_junit.py "${JUNIT_FILES[@]}" "$MERGED_JUNIT"
    
    ./convert_junit.py "$MERGED_JUNIT" "$ALLURE_RESULTS/junit.xml"
    
    # echo "Cleaning up..."
    # rm -f "$MERGED_JUNIT"
    
    # # Clean up individual E2E files if they exist in the results dir
    # if [ -d "$E2E_RESULTS_DIR" ]; then
    #     rm -f "$E2E_RESULTS_DIR"/*.xml
    # fi
    
    # # Clean up origin folder intermediate files
    # for junit_file in "${JUNIT_FILES[@]}"; do
    #     if [[ "$junit_file" != "$ORIGIN_FOLDER/junit_merged.xml" ]]; then
    #         rm -f "$junit_file"
    #     fi
    # done
else
    echo "Error: No test results found!"
    exit 1
fi

# Handle Allure reporting
if [ -d "$ALLURE_HISTORY" ]; then
    cp -r "$ALLURE_HISTORY" "$ALLURE_RESULTS_HISTORY"
fi

allure generate "$ALLURE_RESULTS" -o "$ALLURE_REPORT" --clean

if [ -d "$ALLURE_REPORT_HISTORY" ]; then
    cp -r "$ALLURE_REPORT_HISTORY" "$ALLURE_RESULTS/"
fi

echo "Test execution complete!"
echo "To view the report, run: allure open $ALLURE_REPORT"