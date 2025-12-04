#!/usr/bin/env python3

import xml.etree.ElementTree as ET
import sys
import os
import re
from collections import defaultdict


def determine_test_type(testsuite_name, filename=""):
    """Determine test type from testsuite name or filename"""
    testsuite_name_lower = testsuite_name.lower()
    
    if any(pattern in testsuite_name_lower for pattern in ['unit.', '::unit_tests']):
        return "unit"
    elif any(pattern in testsuite_name_lower for pattern in ['integration.', '::integration_tests']):
        return "integration"
    elif any(pattern in testsuite_name_lower for pattern in ['e2e.', 'feature:', 'scenario:']):
        return "e2e"
    elif filename:
        # Fallback to filename analysis
        if "unit" in filename.lower():
            return "unit"
        elif "integration" in filename.lower():
            return "integration"
        elif "e2e" in filename.lower():
            return "e2e"
    
    return "unknown"


def extract_base_classname(classname):
    """Extract base classname without test type prefix"""
    patterns = [r'^(unit|integration|e2e)\.(.+)$', r'^(.+)::(.+)$']
    
    for pattern in patterns:
        match = re.match(pattern, classname)
        if match:
            return match.groups()[-1]
    
    return classname


def process_testsuite(testsuite, testsuite_dict, source_file=""):
    """Process a testsuite and add testcases to the dictionary"""
    original_name = testsuite.get('name', 'Unknown')
    
    # Determine test type
    test_type = determine_test_type(original_name, source_file)
    
    # Use original name as base
    testsuite_name = original_name
    
    # Ensure test type prefix if not present
    if not testsuite_name.startswith(f"{test_type}."):
        testsuite_name = f"{test_type}.{testsuite_name}"
    
    for testcase in testsuite.findall('testcase'):
        new_testcase = ET.Element("testcase")
        
        # Copy all attributes
        for attr_name, attr_value in testcase.attrib.items():
            new_testcase.set(attr_name, attr_value)
        
        # Update classname with test type prefix if needed
        current_classname = new_testcase.get('classname', '')
        if current_classname and not current_classname.startswith(f"{test_type}."):
            base_classname = extract_base_classname(current_classname)
            new_classname = f"{test_type}.{base_classname}"
            new_testcase.set('classname', new_classname)
        
        # Copy all children
        for child in testcase:
            new_testcase.append(child)
        
        testsuite_dict[testsuite_name].append(new_testcase)


def merge_junit_files(input_files, output_file):
    merged_root = ET.Element("testsuites")
    testsuite_dict = defaultdict(list)
    
    for input_file in input_files:
        try:
            filename = os.path.basename(input_file)
            
            tree = ET.parse(input_file)
            root = tree.getroot()
            
            if root.tag == 'testsuites':
                for testsuite in root.findall('testsuite'):
                    process_testsuite(testsuite, testsuite_dict, filename)
                    
            elif root.tag == 'testsuite':
                process_testsuite(root, testsuite_dict, filename)
                
            else:
                print(f"Warning: Unexpected root tag '{root.tag}' in {input_file}")
                
        except ET.ParseError as e:
            print(f"Warning: Could not parse {input_file}: {e}")
            continue
        except FileNotFoundError:
            print(f"Warning: File not found: {input_file}")
            continue
        except Exception as e:
            print(f"Warning: Error processing {input_file}: {e}")
            continue
    
    # Create merged testsuites
    total_tests = 0
    total_failures = 0
    total_errors = 0
    total_skipped = 0
    total_disabled = 0
    total_time = 0.0
    
    # Sort testsuites by name
    testsuite_items = sorted(testsuite_dict.items(), key=lambda x: x[0])
    
    for testsuite_name, testcases_list in testsuite_items:
        testsuite = ET.Element("testsuite")
        testsuite.set("name", testsuite_name)
        
        tests_count = len(testcases_list)
        failures_count = 0
        errors_count = 0
        skipped_count = 0
        disabled_count = 0
        time_count = 0.0
        
        for testcase in testcases_list:
            testsuite.append(testcase)
            
            if testcase.find('failure') is not None:
                failures_count += 1
            if testcase.find('error') is not None:
                errors_count += 1
            if testcase.find('skipped') is not None:
                skipped_count += 1
            if testcase.get('status') == 'disabled' or 'skip' in testcase.attrib.get('status', '').lower():
                disabled_count += 1
            
            # Sum time
            time_val = testcase.get('time', '0.0')
            try:
                time_count += float(time_val)
            except ValueError:
                pass
        
        testsuite.set("tests", str(tests_count))
        testsuite.set("failures", str(failures_count))
        testsuite.set("errors", str(errors_count))
        testsuite.set("skipped", str(skipped_count))
        testsuite.set("disabled", str(disabled_count))
        testsuite.set("time", str(round(time_count, 3)))
        
        total_tests += tests_count
        total_failures += failures_count
        total_errors += errors_count
        total_skipped += skipped_count
        total_disabled += disabled_count
        total_time += time_count
        
        merged_root.append(testsuite)
    
    # Set root attributes
    merged_root.set('tests', str(total_tests))
    merged_root.set('failures', str(total_failures))
    merged_root.set('errors', str(total_errors))
    merged_root.set('skipped', str(total_skipped))
    merged_root.set('disabled', str(total_disabled))
    merged_root.set('time', str(round(total_time, 3)))
    
    try:
        from xml.dom import minidom
        xml_str = ET.tostring(merged_root, encoding="utf-8")
        pretty_xml = minidom.parseString(xml_str).toprettyxml(indent="    ")
        
        with open(output_file, "w", encoding="utf-8") as f:
            f.write(pretty_xml)
        
        print(f"\nMerged {len(input_files)} JUnit files into: {output_file}")
        print(f"Total testsuites: {len(testsuite_dict)}")
        print(f"Total tests: {total_tests}")
        print(f"Total failures: {total_failures}")
        print(f"Total errors: {total_errors}")
        print(f"Total skipped: {total_skipped}")
        print(f"Total disabled: {total_disabled}")
        print(f"Total time: {round(total_time, 3)}s")
        
        # Print breakdown by test type
        print("\nTest type breakdown:")
        type_counts = defaultdict(int)
        for testsuite_name in testsuite_dict.keys():
            test_type = testsuite_name.split('.')[0] if '.' in testsuite_name else "unknown"
            type_counts[test_type] += len(testsuite_dict[testsuite_name])
        
        for test_type, count in sorted(type_counts.items()):
            print(f"  {test_type}: {count} tests")
        
    except Exception as e:
        print(f"Error writing merged file: {e}")
        sys.exit(1)


def main():
    if len(sys.argv) < 3:
        print("Usage: python3 merge_junit.py <input1.xml> [input2.xml ...] <output.xml>")
        print("Example: python3 merge_junit.py junit_unit.xml junit_integration.xml junit_e2e.xml merged.xml")
        sys.exit(1)
    
    input_files = sys.argv[1:-1]
    output_file = sys.argv[-1]
    
    if not input_files:
        print("Error: No input files specified")
        sys.exit(1)
    
    merge_junit_files(input_files, output_file)


if __name__ == "__main__":
    main()