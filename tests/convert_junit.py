#!/usr/bin/env python3

import xml.etree.ElementTree as ET
import re
import sys
from collections import defaultdict


def use_case_converter(testsuite_groups, match, testcase):
    _, class_name, rest_of_name = match.groups()
    class_name = f"unit.{class_name}"
    new_test_name = rest_of_name
    new_testcase = ET.Element("testcase")
    new_testcase.set("name", new_test_name)
    new_testcase.set("classname", class_name)
    for attr_name, attr_value in testcase.attrib.items():
        if attr_name not in ["name", "classname"]:
            new_testcase.set(attr_name, attr_value)
    for child in testcase:
        new_testcase.append(child)
    testsuite_groups[class_name].append(new_testcase)


def integration_test_converter(testsuite_groups, match, testcase):
    """Converter for integration tests"""
    test_type = "integration"
    _, test_module, test_name = match.groups()
    class_name = f"{test_type}.{test_module}"
    
    new_testcase = ET.Element("testcase")
    new_testcase.set("name", test_name)
    new_testcase.set("classname", class_name)
    
    for attr_name, attr_value in testcase.attrib.items():
        if attr_name not in ["name", "classname"]:
            new_testcase.set(attr_name, attr_value)
    
    for child in testcase:
        new_testcase.append(child)
    
    testsuite_groups[class_name].append(new_testcase)


def e2e_feature_converter(testsuite_groups, match, testcase):
    """Converter for E2E feature tests from cucumber output"""
    feature_name = match.group(1).strip()
    class_name = f"e2e.{feature_name.replace(' ', '_').lower()}"
    
    # Extract scenario name from the testcase name
    original_name = testcase.get("name", "")
    scenario_match = re.search(r'Scenario: ([^:]+)', original_name)
    if scenario_match:
        scenario_name = scenario_match.group(1).strip()
    else:
        # Fallback: use the original name
        scenario_name = original_name
    
    new_testcase = ET.Element("testcase")
    new_testcase.set("name", scenario_name)
    new_testcase.set("classname", class_name)
    
    # Copy all attributes except name
    for attr_name, attr_value in testcase.attrib.items():
        if attr_name not in ["name", "classname"]:
            new_testcase.set(attr_name, attr_value)
    
    # Copy all children (system-out, failure, etc.)
    for child in testcase:
        new_testcase.append(child)
    
    testsuite_groups[class_name].append(new_testcase)


def e2e_scenario_converter(testsuite_groups, match, testcase):
    """Alternative converter for E2E scenario names"""
    scenario_name = match.group(1).strip()
    # Try to extract feature from classname or name
    original_name = testcase.get("name", "")
    feature_match = re.search(r'Feature: ([^:]+)', original_name)
    if feature_match:
        feature_name = feature_match.group(1).strip().replace(' ', '_').lower()
        class_name = f"e2e.{feature_name}"
    else:
        # Use generic classname
        class_name = "e2e tests"
    
    new_testcase = ET.Element("testcase")
    new_testcase.set("name", scenario_name)
    new_testcase.set("classname", class_name)
    
    for attr_name, attr_value in testcase.attrib.items():
        if attr_name not in ["name", "classname"]:
            new_testcase.set(attr_name, attr_value)
    
    for child in testcase:
        new_testcase.append(child)
    
    testsuite_groups[class_name].append(new_testcase)


def e2e_fallback_converter(testsuite_groups, testcase):
    """Fallback converter for E2E tests that don't match other patterns"""
    original_name = testcase.get("name", "")
    classname = testcase.get("classname", "")
    
    # try to determine if this is an E2E test
    if "Feature:" in original_name or "Scenario:" in original_name:
        feature_match = re.search(r'Feature: ([^:]+)', original_name)
        if feature_match:
            feature_name = feature_match.group(1).strip().replace(' ', '_').lower()
            class_name = f"e2e.{feature_name}"
        else:
            class_name = "e2e.unknown_feature"
        
        new_testcase = ET.Element("testcase")
        new_testcase.set("name", original_name)
        new_testcase.set("classname", class_name)
        
        for attr_name, attr_value in testcase.attrib.items():
            if attr_name not in ["name", "classname"]:
                new_testcase.set(attr_name, attr_value)
        
        for child in testcase:
            new_testcase.append(child)
        
        testsuite_groups[class_name].append(new_testcase)
        return True
    
    return False


def convert_junit_xml(input_file, output_file):
    matches_converters = [
        # Unit tests
        (r'^([^:]+)::use_cases::(.+?)_use_cases::unit_tests::(.+)$', use_case_converter), 
        (r'^([^:]+)::validators::(.+?)_validator::unit_tests::(.+)$', use_case_converter), 
        (r'^([^:]+)::entities::([^:]+)::unit_tests::(.+)$', use_case_converter),
        
        # Integration tests
        (r'^([^:]+)::use_cases::(.+?)_use_cases::integration_tests::(.+)$', integration_test_converter),
        
        # E2E tests - cucumber JUnit format patterns
        (r'^Feature: ([^:]+):', e2e_feature_converter),
        (r'Scenario: ([^:]+)', e2e_scenario_converter),
        
        # Fallback patterns
        (r'^([^:]+)::([^:]+)::(.+)$', use_case_converter),
    ]
    
    try:
        tree = ET.parse(input_file)
        root = tree.getroot()
        
        if root.tag == 'testsuites':
            testsuites = root.findall('testsuite')
        else:
            testsuites = [root] if root.tag == 'testsuite' else root.findall('testsuite')
        
        testsuites_attrib = root.attrib.copy()
        new_root = ET.Element("testsuites", testsuites_attrib)
        testsuite_groups = defaultdict(list)
        
        total_tests = 0
        total_failures = 0
        total_errors = 0
        total_skipped = 0
        total_disabled = 0
        
        for testsuite in testsuites:
            for testcase in testsuite.findall("testcase"):
                original_name = testcase.get("name", "")
                converted = False
                
                for match_format, converter in matches_converters:
                    match = re.match(match_format, original_name)
                    if match:
                        converter(testsuite_groups, match, testcase)
                        converted = True
                        break
                
                if not converted:
                    if e2e_fallback_converter(testsuite_groups, testcase):
                        converted = True
                
                if not converted:
                    print(f"Not converted: {original_name}")
                    class_name = testcase.get("classname", "Unknown")
                    new_testcase = ET.Element("testcase")
                    new_testcase.set("name", original_name)
                    new_testcase.set("classname", class_name)
                    for attr_name, attr_value in testcase.attrib.items():
                        if attr_name not in ["name", "classname"]:
                            new_testcase.set(attr_name, attr_value)
                    for child in testcase:
                        new_testcase.append(child)
                    testsuite_groups[class_name].append(new_testcase)
        
        # sort and create testsuites
        testsuite_items = sorted(list(testsuite_groups.items()), key=lambda e: e[0])
        for class_name, testcases in testsuite_items:
            testsuite = ET.Element("testsuite")
            testsuite.set("name", class_name)
            testsuite.set("tests", str(len(testcases)))
            
            failures = sum(1 for tc in testcases if tc.find('failure') is not None)
            errors = sum(1 for tc in testcases if tc.find('error') is not None)
            skipped = sum(1 for tc in testcases if tc.find('skipped') is not None)
            disabled = sum(1 for tc in testcases if tc.get('status') == 'disabled' or 'skip' in tc.attrib.get('status', '').lower())
            
            testsuite.set("failures", str(failures))
            testsuite.set("errors", str(errors))
            testsuite.set("skipped", str(skipped))
            testsuite.set("disabled", str(disabled))
            
            total_tests += len(testcases)
            total_failures += failures
            total_errors += errors
            total_skipped += skipped
            total_disabled += disabled
            
            for testcase in testcases:
                testsuite.append(testcase)
            new_root.append(testsuite)
        
        new_root.set("tests", str(total_tests))
        new_root.set("failures", str(total_failures))
        new_root.set("errors", str(total_errors))
        new_root.set("skipped", str(total_skipped))
        new_root.set("disabled", str(total_disabled))
        
        # write resulting file
        from xml.dom import minidom
        xml_str = ET.tostring(new_root, encoding="utf-8")
        pretty_xml = minidom.parseString(xml_str).toprettyxml(indent="    ")
        
        with open(output_file, "w", encoding="utf-8") as f:
            f.write(pretty_xml)
        
        print(f"Conversion complete. Output saved to: {output_file}")
        print(f"Total testsuites created: {len(testsuite_groups)}")
        print(f"Total tests: {total_tests}")
        print(f"Total failures: {total_failures}")
        print(f"Total errors: {total_errors}")
        print(f"Total skipped: {total_skipped}")
        print(f"Total disabled: {total_disabled}")
        
    except ET.ParseError as e:
        print(f"Error parsing XML file: {e}")
        sys.exit(1)
    except Exception as e:
        print(f"Error: {e}")
        sys.exit(1)


def main():
    if len(sys.argv) < 2:
        print("Usage: python3 convert_junit.py <input_file> [output_file]")
        print("Example: python3 convert_junit.py input.xml output.xml")
        sys.exit(1)
    
    input_file = sys.argv[1]
    output_file = sys.argv[2] if len(sys.argv) > 2 else f"converted_{input_file}"
    
    convert_junit_xml(input_file, output_file)


if __name__ == "__main__":
    main()