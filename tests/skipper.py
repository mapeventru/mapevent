#!/usr/bin/env python3

import json
import sys
import os
import xml.etree.ElementTree as ET
from xml.dom import minidom
from collections import defaultdict
from convert_junit import convert_junit_xml


def create_skipped_junit_from_rust_metadata(json_file, output_file):
    try:
        with open(json_file, 'r') as f:
            data = json.load(f)
        
        rust_suites = data.get('rust-suites', {})
        tests_data = rust_suites.get('tests', {})
        testcases = tests_data.get('testcases', {})
        
        testsuites = ET.Element('testsuites')
        testsuites.set('tests', str(data.get('test-count', 0)))
        testsuites.set('failures', '0')
        testsuites.set('errors', '0')
        testsuites.set('disabled', '0')
        
        testsuite_groups = defaultdict(list)
        
        for test_name, test_info in testcases.items():
            class_name = determine_classname(test_name)
            filter_match = test_info.get('filter-match', {})
            match_status = filter_match.get('status', {})
            if match_status != "matches":
                continue
            
            testcase = ET.Element('testcase')
            testcase.set('name', test_name)
            testcase.set('classname', class_name)
            testcase.set('time', '0.0')
            
            skipped = ET.Element('skipped')
            skipped.set('message', 'Test was skipped during conversion from Rust metadata')
            testcase.append(skipped)
            
            testsuite_groups[class_name].append(testcase)
        
        total_tests = 0
        for class_name, testcases_list in testsuite_groups.items():
            testsuite = ET.Element('testsuite')
            testsuite.set('name', class_name)
            testsuite.set('tests', str(len(testcases_list)))
            testsuite.set('failures', '0')
            testsuite.set('errors', '0')
            testsuite.set('skipped', str(len(testcases_list)))
            testsuite.set('time', '0.0')
            
            for testcase in testcases_list:
                testsuite.append(testcase)
            
            testsuites.append(testsuite)
            total_tests += len(testcases_list)
        
        testsuites.set('tests', str(total_tests))
        
        xml_str = ET.tostring(testsuites, encoding='utf-8')
        pretty_xml = minidom.parseString(xml_str).toprettyxml(indent='    ')
        
        with open(output_file, 'w', encoding='utf-8') as f:
            f.write(pretty_xml)
        
        print(f"Conversion complete. Output saved to: {output_file}")
        print(f"Total testsuites created: {len(testsuite_groups)}")
        print(f"Total tests: {total_tests}")
        print(f"All tests marked as skipped")
        
    except Exception as e:
        print(f"Error: {e}")
        sys.exit(1)

        
def determine_classname(test_name):
    import re
    
    unit_patterns = [
        r'^([^:]+)::use_cases::(.+?)_use_cases::unit_tests::(.+)$',
        r'^([^:]+)::validators::(.+?)_validator::unit_tests::(.+)$', 
        r'^([^:]+)::entities::([^:]+)::unit_tests::(.+)$'
    ]
    
    integration_patterns = [
        r'^([^:]+)::use_cases::(.+?)_use_cases::integration_tests::(.+)$'
    ]

    e2e_patterns = [
        r'^Feature: ([^:]+):',  # Matches cucumber JUnit format
        r'Scenario: ([^:]+)',   # Matches scenario names
    ]
    
    for pattern in unit_patterns:
        match = re.match(pattern, test_name)
        if match:
            _, class_name, _ = match.groups()
            return f"unit.{class_name}"
    
    for pattern in integration_patterns:
        match = re.match(pattern, test_name)
        if match:
            _, test_module, _ = match.groups()
            return f"integration.{test_module}"
    
    # Add E2E patterns for cucumber format
    for pattern in e2e_patterns:
        match = re.match(pattern, test_name)
        if match:
            feature_or_scenario = match.group(1).strip()
            if pattern.startswith('Feature:'):
                return f"e2e.{feature_or_scenario}"
    
    parts = test_name.split('::')
    if len(parts) >= 2:
        test_type = parts[0]
        class_component = parts[1]
        return f"{test_type}.{class_component}"
    
    return "unknown.Unknown"


def main():
    if len(sys.argv) < 2:
        print("Usage: python3 rust_metadata_to_junit.py <input_json_file> [output_xml_file]")
        print("Example: python3 rust_metadata_to_junit.py rust_metadata.json junit_skipped.xml")
        sys.exit(1)
    
    input_file = sys.argv[1]
    output_file = sys.argv[2] if len(sys.argv) > 2 else "junit_skipped.xml"
    # temp_file = f"temp_{output_file}
    output_dir = os.path.dirname(output_file)
    output_filename = os.path.basename(output_file)
    temp_file = os.path.join(output_dir, f"temp_{output_filename}")

    create_skipped_junit_from_rust_metadata(input_file, temp_file)
    
    # if len(sys.argv) <= 2:
        # converted_output = f"converted_{output_file}"
    converted_output = f"{output_file}"
    convert_junit_xml(temp_file, converted_output)
    print(f"Also created converted version: {converted_output}")


if __name__ == "__main__":
    main()