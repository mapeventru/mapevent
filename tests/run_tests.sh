#!/bin/bash

ORIGIN_JUNIT="junit.xml"
ORIGIN_FOLDER="../target/nextest/ci"
OUTPUT_JUNIT="junit.xml"
ALLURE_RESULTS="../allure/allure-results"
ALLURE_HISTORY="../allure/allure-history/"
ALLURE_RESULTS_HISTORY="$ALLURE_RESULTS/history/"
ALLURE_REPORT="../allure/allure-report"
ALLURE_REPORT_HISTORY="$ALLURE_REPORT/history"

cargo nextest run --package tests --tests --test-threads 2 --profile ci -- unit_tests
./convert.py "$ORIGIN_FOLDER/$ORIGIN_JUNIT" "$ALLURE_RESULTS/$OUTPUT_JUNIT"
cp -r "$ALLURE_HISTORY" "$ALLURE_RESULTS_HISTORY"
allure generate "$ALLURE_RESULTS" -o "$ALLURE_REPORT" --clean
# cp -r "$ALLURE_REPORT_HISTORY" "$ALLURE_HISTORY"
if [ -d "$ALLURE_REPORT_HISTORY" ]; then
  cp -r "$ALLURE_REPORT_HISTORY" "$ALLURE_RESULTS/"
fi
allure open "$ALLURE_REPORT"