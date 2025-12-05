#!/bin/bash

ORIGIN_FOLDER="../target/nextest/ci"
ALLURE_RESULTS="../allure/allure-results"
ALLURE_HISTORY="../allure/allure-history/"
ALLURE_RESULTS_HISTORY="$ALLURE_RESULTS/history/"
ALLURE_REPORT="../allure/allure-report"
ALLURE_REPORT_HISTORY="$ALLURE_REPORT/history"
E2E_RESULTS_DIR="../target/nextest/ci/e2e_temp"

mkdir -p "$ORIGIN_FOLDER"
mkdir -p "$E2E_RESULTS_DIR"

declare -a JUNIT_FILES=()
declare -a FAILED_TESTS=()
RET_CODE=0

run_tests() {
    local test_type=$1
    local package=$2
    local test_name_filter=$3
    
    echo "Running $test_type tests..."
    local ret_code=0

    if [ "$test_type" = "e2e" ]; then
        cd ..
        cargo run --bin bdd --release
        ret_code=$?
        cd tests
        
        find "$ORIGIN_FOLDER" -name "*_e2e.xml" ! -name 'junit_e2e.xml' -exec mv {} "$E2E_RESULTS_DIR/" \;
        
        if [ -d "$E2E_RESULTS_DIR" ] && [ "$(ls -A $E2E_RESULTS_DIR/*_e2e.xml 2>/dev/null)" ]; then
            ./merge_e2e_xml.py "$E2E_RESULTS_DIR" "$ORIGIN_FOLDER/junit_e2e.xml"
            JUNIT_FILES+=("$ORIGIN_FOLDER/junit_e2e.xml")
            echo "Saved merged E2E tests to $ORIGIN_FOLDER/junit_e2e.xml"
        else
            echo "Warning: No E2E test results found"
        fi
    else
        cargo nextest run --release --package "$package" --tests --test-threads 2 --profile ci -- "$test_name_filter"
        ret_code=$?
        
        local junit_file="$ORIGIN_FOLDER/junit_${test_type}.xml"
        
        if [ -f "$ORIGIN_FOLDER/junit.xml" ]; then
            mv "$ORIGIN_FOLDER/junit.xml" "$junit_file"
            JUNIT_FILES+=("$junit_file")
            echo "Saved $test_type tests to $junit_file"
        else
            echo "Warning: No test results found for $test_type tests"
        fi
    fi
    
    # Track failed tests
    if [ $ret_code -ne 0 ]; then
        FAILED_TESTS+=("$test_type")
        RET_CODE=$ret_code
    fi
    
    return $ret_code
}

create_skipped_integration() {
    echo "Unit tests failed, creating skipped integration tests report..."
    cargo nextest list --release --package tests --tests integration_tests --message-format json > "$ORIGIN_FOLDER/skipped.json"
    python3 skipper.py "$ORIGIN_FOLDER/skipped.json" "$ORIGIN_FOLDER/junit_integration.xml"
    
    if [ -f "$ORIGIN_FOLDER/junit_integration.xml" ]; then
        JUNIT_FILES+=("$ORIGIN_FOLDER/junit_integration.xml")
        echo "Created skipped integration tests report"
    fi
}

create_skipped_e2e() {
    echo "Previous tests failed, creating skipped E2E tests report..."
    python3 create_skipped_e2e.py ../bdd/src/features "$ORIGIN_FOLDER/junit_e2e.xml"
    
    if [ -f "$ORIGIN_FOLDER/junit_e2e.xml" ]; then
        JUNIT_FILES+=("$ORIGIN_FOLDER/junit_e2e.xml")
        echo "Created skipped E2E tests report"
    fi
}

# Run unit tests
run_tests "unit" "tests" "unit_tests"
UNIT_STATUS=$?

# Run integration tests based on unit test results
if [ $UNIT_STATUS -eq 0 ]; then
    run_tests "integration" "tests" "integration_tests"
    INTEGRATION_STATUS=$?
else
    echo "Unit tests failed, skipping integration test execution"
    create_skipped_integration
    INTEGRATION_STATUS=0  # Set to 0 since we're creating a skipped report
fi

# Run E2E tests based on previous test results
if [ $UNIT_STATUS -eq 0 ] && [ $INTEGRATION_STATUS -eq 0 ]; then
    run_tests "e2e" "e2e" "e2e_tests"
    E2E_STATUS=$?
else
    echo "Previous tests failed, skipping E2E test execution"
    create_skipped_e2e
    E2E_STATUS=0  # Set to 0 since we're creating a skipped report
fi

# Check if any tests failed
if [ ${#FAILED_TESTS[@]} -gt 0 ]; then
    echo "WARNING: The following test stages failed: ${FAILED_TESTS[*]}"
    echo "Created skipped reports for subsequent test stages"
fi

# Process results and generate Allure report
MERGED_JUNIT="$ORIGIN_FOLDER/junit_merged.xml"

if [ ${#JUNIT_FILES[@]} -gt 0 ]; then
    echo "Merging junit files: ${JUNIT_FILES[*]}"
    
    ./merge_junit.py "${JUNIT_FILES[@]}" "$MERGED_JUNIT"
    
    ./convert_junit.py "$MERGED_JUNIT" "$ALLURE_RESULTS/junit.xml"
    
    echo "Cleaning up"
    rm -f "$ORIGIN_FOLDER"/junit_*.xml
    rm -f "$ORIGIN_FOLDER/skipped.json"
    rm -rf "$E2E_RESULTS_DIR"
else
    echo "Error: No test results found!"
    exit 1
fi

if [ -d "$ALLURE_HISTORY" ]; then
    mkdir -p "$ALLURE_RESULTS_HISTORY"
    cp -r "$ALLURE_HISTORY"/* "$ALLURE_RESULTS_HISTORY/" 2>/dev/null || true
fi

allure generate "$ALLURE_RESULTS" -o "$ALLURE_REPORT" --clean

if [ -d "$ALLURE_REPORT_HISTORY" ]; then
    mkdir -p "$ALLURE_RESULTS"
    cp -r "$ALLURE_REPORT_HISTORY" "$ALLURE_RESULTS/"
fi

allure open "$ALLURE_REPORT"

# Exit with appropriate code
if [ $RET_CODE -ne 0 ]; then
    exit $RET_CODE
fi