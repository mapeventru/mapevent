#!/usr/bin/env python3

import xml.etree.ElementTree as ET
import os
import sys
import re
from collections import defaultdict


def extract_feature_name(filename):
    """Extract feature name from filename like event_creation_e2e.xml"""
    # Remove .xml extension and _e2e suffix
    base_name = os.path.basename(filename).replace('.xml', '').replace('_e2e', '')
    # Convert snake_case to Title Case with spaces
    feature_name = ' '.join(word.capitalize() for word in base_name.split('_'))
    return feature_name


def process_e2e_file(filepath, testsuite_dict):
    """Process a single E2E XML file and add to testsuite dictionary"""
    try:
        tree = ET.parse(filepath)
        root = tree.getroot()
        
        if root.tag == 'testsuites':
            testsuites = root.findall('testsuite')
        elif root.tag == 'testsuite':
            testsuites = [root]
        else:
            testsuites = root.findall('testsuite')
        
        for testsuite in testsuites:
            # Extract feature name from testsuite name or filename
            original_name = testsuite.get('name', '')
            match = re.search(r'Feature: ([^:]+)', original_name)
            if match:
                feature_name = match.group(1).strip()
            else:
                # Fallback to filename
                feature_name = extract_feature_name(filepath)
            
            # Create testsuite name
            testsuite_name = f"e2e.{feature_name.replace(' ', '_').lower()}"
            
            for testcase in testsuite.findall('testcase'):
                # Create new testcase element
                new_testcase = ET.Element("testcase")
                
                # Copy all attributes
                for attr_name, attr_value in testcase.attrib.items():
                    new_testcase.set(attr_name, attr_value)
                
                # Set classname based on feature
                original_classname = testcase.get('classname', '')
                if original_classname:
                    new_testcase.set('classname', f"e2e.{original_classname}")
                else:
                    new_testcase.set('classname', testsuite_name)
                
                # Copy all children (system-out, etc.)
                for child in testcase:
                    new_testcase.append(child)
                
                # Add to testsuite dictionary
                testsuite_dict[testsuite_name].append(new_testcase)
                
    except ET.ParseError as e:
        print(f"Warning: Could not parse {filepath}: {e}")
    except Exception as e:
        print(f"Error processing {filepath}: {e}")


def merge_e2e_files(e2e_dir, output_file):
    """Merge all E2E XML files from a directory"""
    testsuite_dict = defaultdict(list)
    
    # Find all E2E XML files
    e2e_files = []
    for filename in os.listdir(e2e_dir):
        if filename.endswith('_e2e.xml') or filename.endswith('.xml'):
            e2e_files.append(os.path.join(e2e_dir, filename))
    
    if not e2e_files:
        print(f"No E2E XML files found in {e2e_dir}")
        return
    
    print(f"Found {len(e2e_files)} E2E files:")
    for filepath in e2e_files:
        print(f"  - {os.path.basename(filepath)}")
    
    # Process each E2E file
    for filepath in e2e_files:
        process_e2e_file(filepath, testsuite_dict)
    
    # Create merged XML structure
    merged_root = ET.Element("testsuites")
    
    total_tests = 0
    total_failures = 0
    total_errors = 0
    total_skipped = 0
    total_time = 0.0
    
    # Create testsuite elements for each feature
    for testsuite_name, testcases in testsuite_dict.items():
        testsuite = ET.Element("testsuite")
        testsuite.set("name", testsuite_name)
        testsuite.set("tests", str(len(testcases)))
        
        failures = 0
        errors = 0
        skipped = 0
        time_sum = 0.0
        
        for testcase in testcases:
            testsuite.append(testcase)
            
            if testcase.find('failure') is not None:
                failures += 1
            if testcase.find('error') is not None:
                errors += 1
            if testcase.find('skipped') is not None:
                skipped += 1
            
            # Sum time
            time_val = testcase.get('time', '0.0')
            try:
                time_sum += float(time_val)
            except ValueError:
                pass
        
        testsuite.set("failures", str(failures))
        testsuite.set("errors", str(errors))
        testsuite.set("skipped", str(skipped))
        testsuite.set("time", str(round(time_sum, 3)))
        
        total_tests += len(testcases)
        total_failures += failures
        total_errors += errors
        total_skipped += skipped
        total_time += time_sum
        
        merged_root.append(testsuite)
    
    # Set root attributes
    merged_root.set("tests", str(total_tests))
    merged_root.set("failures", str(total_failures))
    merged_root.set("errors", str(total_errors))
    merged_root.set("skipped", str(total_skipped))
    merged_root.set("time", str(round(total_time, 3)))
    
    # Write output file
    try:
        from xml.dom import minidom
        xml_str = ET.tostring(merged_root, encoding="utf-8")
        pretty_xml = minidom.parseString(xml_str).toprettyxml(indent="    ")
        
        with open(output_file, "w", encoding="utf-8") as f:
            f.write(pretty_xml)
        
        print(f"\nMerged {len(e2e_files)} E2E files into: {output_file}")
        print(f"Total testsuites created: {len(testsuite_dict)}")
        print(f"Total tests: {total_tests}")
        print(f"Total failures: {total_failures}")
        print(f"Total errors: {total_errors}")
        print(f"Total skipped: {total_skipped}")
        
        print("\nE2E testsuite breakdown:")
        for testsuite_name in sorted(testsuite_dict.keys()):
            count = len(testsuite_dict[testsuite_name])
            print(f"  {testsuite_name}: {count} tests")
        
    except Exception as e:
        print(f"Error writing merged file: {e}")
        sys.exit(1)


def main():
    if len(sys.argv) < 3:
        print("Usage: python3 merge_e2e_xml.py <e2e_directory> <output_file>")
        print("Example: python3 merge_e2e_xml.py ./e2e_results junit_e2e.xml")
        sys.exit(1)
    
    e2e_dir = sys.argv[1]
    output_file = sys.argv[2]
    
    if not os.path.exists(e2e_dir):
        print(f"Error: Directory '{e2e_dir}' does not exist")
        sys.exit(1)
    
    merge_e2e_files(e2e_dir, output_file)


if __name__ == "__main__":
    main()