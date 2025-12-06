#!/bin/bash

set -ex

# cd ..

cargo fmt -- --check
cargo clippy -- -D warnings

ORIGIN_FOLDER="target/nextest/ci"
BDD_JUNIT_TEST_PATH="target/nextest/ci/e2e_temp"
SCRIPT_BDD_JUNIT_TEST_PATH="target/nextest/ci/e2e_temp"
ALLURE_RESULTS="allure/allure-results"
ALLURE_HISTORY="allure/allure-history/"
ALLURE_RESULTS_HISTORY="$ALLURE_RESULTS/history/"
ALLURE_REPORT="allure/allure-report"
ALLURE_REPORT_HISTORY="$ALLURE_REPORT/history"
E2E_RESULTS_DIR="target/nextest/ci/e2e_temp"

mkdir -p "$ORIGIN_FOLDER"
mkdir -p "$BDD_JUNIT_TEST_PATH"
mkdir -p "$E2E_RESULTS_DIR"

declare -a JUNIT_FILES=()
declare -a FAILED_TESTS=()
RET_CODE=0

run_tests() {
    local test_type=$1
    local package=$2
    local test_name_filter=$3
    
    echo "running $test_type tests..."
    local ret_code=0

    if [ "$test_type" = "e2e" ]; then
        export BDD_JUNIT_TEST_PATH
        cargo run --bin bdd --release
        ret_code=$?
        
        # find "$ORIGIN_FOLDER" -name "*_e2e.xml" ! -name 'junit_e2e.xml' -exec mv {} "$E2E_RESULTS_DIR/" \;
        if [ -d "$BDD_JUNIT_TEST_PATH" ] && [ "$(ls -A $BDD_JUNIT_TEST_PATH/*_e2e.xml)" ]; then
            ./tests/merge_e2e_xml.py "$BDD_JUNIT_TEST_PATH" "$ORIGIN_FOLDER/junit_e2e.xml"
            JUNIT_FILES+=("$ORIGIN_FOLDER/junit_e2e.xml")
            echo "saved merged e2e tests to $ORIGIN_FOLDER/junit_e2e.xml"
        else
            echo "warning: no e2e test results found"
        fi
    else
        cargo nextest run --release --package "$package" --tests --test-threads 2 --profile ci -- "$test_name_filter"
        ret_code=$?
        
        local junit_file="$ORIGIN_FOLDER/junit_${test_type}.xml"
        
        if [ -f "$ORIGIN_FOLDER/junit.xml" ]; then
            mv "$ORIGIN_FOLDER/junit.xml" "$junit_file"
            JUNIT_FILES+=("$junit_file")
            echo "saved $test_type tests to $junit_file"
        else
            echo "warning: no test results found for $test_type tests"
        fi
    fi
    
    if [ $ret_code -ne 0 ]; then
        FAILED_TESTS+=("$test_type")
        RET_CODE=$ret_code
    fi
    
    return $ret_code
}

create_skipped_integration() {
    echo "unit tests failed, creating skipped integration tests report..."
    cargo nextest list --release --package tests --tests integration_tests --message-format json > "$ORIGIN_FOLDER/skipped.json"
    python3 skipper.py "$ORIGIN_FOLDER/skipped.json" "$ORIGIN_FOLDER/junit_integration.xml"
    
    if [ -f "$ORIGIN_FOLDER/junit_integration.xml" ]; then
        JUNIT_FILES+=("$ORIGIN_FOLDER/junit_integration.xml")
        echo "Created skipped integration tests report"
    fi
}

create_skipped_e2e() {
    echo "previous tests failed, creating skipped e2e tests report..."
    python3 create_skipped_e2e.py ./bdd/src/features "$ORIGIN_FOLDER/junit_e2e.xml"
    
    if [ -f "$ORIGIN_FOLDER/junit_e2e.xml" ]; then
        JUNIT_FILES+=("$ORIGIN_FOLDER/junit_e2e.xml")
        echo "created skipped e2e tests report"
    fi
}

##### RUN
run_tests "unit" "tests" "unit_tests"
UNIT_STATUS=$?

if [ $UNIT_STATUS -eq 0 ]; then
    run_tests "integration" "tests" "integration_tests"
    INTEGRATION_STATUS=$?
else
    echo "unit tests failed, skipping integration test execution"
    create_skipped_integration
    INTEGRATION_STATUS=0
fi

if [ $UNIT_STATUS -eq 0 ] && [ $INTEGRATION_STATUS -eq 0 ]; then
    run_tests "e2e" "e2e" "e2e_tests"
    E2E_STATUS=$?
else
    echo "previous tests failed, skipping e2e test execution"
    create_skipped_e2e
    E2E_STATUS=0
fi

if [ ${#FAILED_TESTS[@]} -gt 0 ]; then
    echo "WARNING: following test stages failed: ${FAILED_TESTS[*]}"
    echo "created skipped reports for these test stages"
fi

##### CONVERT
MERGED_JUNIT="$ORIGIN_FOLDER/junit_merged.xml"

if [ ${#JUNIT_FILES[@]} -gt 0 ]; then
    echo "merging junit files: ${JUNIT_FILES[*]}"

    ./tests/merge_junit.py "${JUNIT_FILES[@]}" "$MERGED_JUNIT"
    
    ./tests/convert_junit.py "$MERGED_JUNIT" "$ALLURE_RESULTS/junit.xml"
    
    echo "cleaning up"
    rm -f "$ORIGIN_FOLDER"/junit_*.xml
    rm -f "$ORIGIN_FOLDER/skipped.json"
    rm -rf "$E2E_RESULTS_DIR"
else
    echo "error: no test results found!"
    exit 1
fi

#### REPORT
if [ -d "$ALLURE_HISTORY" ]; then
    mkdir -p "$ALLURE_RESULTS_HISTORY"
    cp -r "$ALLURE_HISTORY"/* "$ALLURE_RESULTS_HISTORY/" 2>/dev/null || true
fi

allure generate "$ALLURE_RESULTS" -o "$ALLURE_REPORT" --clean --single-file

if [ -d "$ALLURE_REPORT_HISTORY" ]; then
    mkdir -p "$ALLURE_RESULTS"
    cp -r "$ALLURE_REPORT_HISTORY" "$ALLURE_RESULTS/"
fi

ls "$ALLURE_RESULTS"

allure open "$ALLURE_REPORT"

if [ $RET_CODE -ne 0 ]; then
    exit $RET_CODE
fi