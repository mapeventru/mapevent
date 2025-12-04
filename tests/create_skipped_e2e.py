#!/usr/bin/env python3

import os
import sys
import xml.etree.ElementTree as ET
from xml.dom import minidom
import re
from collections import defaultdict


def parse_feature_file(feature_path):
    """Parse a feature file and extract scenarios"""
    scenarios = []
    
    try:
        with open(feature_path, 'r', encoding='utf-8') as f:
            lines = f.readlines()
        
        current_feature = None
        current_scenario = None
        in_scenario = False
        
        for line in lines:
            line = line.strip()
            
            # Extract feature name
            if line.startswith('Feature:'):
                current_feature = line.replace('Feature:', '').strip()
                continue
            
            # Extract scenario name
            if line.startswith('Scenario:'):
                if current_scenario:
                    scenarios.append({
                        'feature': current_feature,
                        'scenario': current_scenario,
                        'status': 'skipped'
                    })
                
                current_scenario = line.replace('Scenario:', '').strip()
                in_scenario = True
                continue
            
            # Extract scenario outline examples
            if line.startswith('Scenario Outline:'):
                if current_scenario:
                    scenarios.append({
                        'feature': current_feature,
                        'scenario': current_scenario,
                        'status': 'skipped'
                    })
                
                current_scenario = line.replace('Scenario Outline:', '').strip()
                in_scenario = True
                continue
        
        # Add the last scenario
        if current_scenario:
            scenarios.append({
                'feature': current_feature,
                'scenario': current_scenario,
                'status': 'skipped'
            })
    
    except Exception as e:
        print(f"Warning: Could not parse feature file {feature_path}: {e}")
    
    return scenarios


def create_skipped_e2e_xml(features_dir, output_file):
    """Create a JUnit XML file with skipped E2E tests from feature files"""
    
    if not os.path.exists(features_dir):
        print(f"Error: Features directory '{features_dir}' does not exist")
        sys.exit(1)
    
    # Find all feature files
    feature_files = []
    for root, dirs, files in os.walk(features_dir):
        for file in files:
            if file.endswith('.feature'):
                feature_files.append(os.path.join(root, file))
    
    if not feature_files:
        print(f"No feature files found in {features_dir}")
        # Create minimal XML with one skipped test
        testsuites = ET.Element('testsuites')
        testsuite = ET.Element('testsuite')
        testsuite.set('name', 'e2e.skipped')
        testsuite.set('tests', '1')
        testsuite.set('failures', '0')
        testsuite.set('errors', '0')
        testsuite.set('skipped', '1')
        testsuite.set('time', '0.0')
        
        testcase = ET.Element('testcase')
        testcase.set('name', 'No feature files found')
        testcase.set('classname', 'e2e.skipped')
        testcase.set('time', '0.0')
        
        skipped = ET.Element('skipped')
        skipped.set('message', 'No feature files found in the features directory')
        testcase.append(skipped)
        
        testsuite.append(testcase)
        testsuites.append(testsuite)
        testsuites.set('tests', '1')
        testsuites.set('failures', '0')
        testsuites.set('errors', '0')
        testsuites.set('skipped', '1')
        
        xml_str = ET.tostring(testsuites, encoding='utf-8')
        pretty_xml = minidom.parseString(xml_str).toprettyxml(indent='    ')
        
        with open(output_file, 'w', encoding='utf-8') as f:
            f.write(pretty_xml)
        
        print(f"Created minimal skipped E2E XML at {output_file}")
        return
    
    print(f"Found {len(feature_files)} feature files")
    
    # Parse all feature files
    all_scenarios = []
    for feature_file in feature_files:
        scenarios = parse_feature_file(feature_file)
        all_scenarios.extend(scenarios)
        print(f"  {os.path.basename(feature_file)}: {len(scenarios)} scenarios")
    
    # Group scenarios by feature
    feature_groups = defaultdict(list)
    for scenario in all_scenarios:
        feature_name = scenario['feature']
        if not feature_name:
            feature_name = "Unknown_Feature"
        
        # Clean feature name for use as classname
        clean_feature_name = re.sub(r'[^\w\s-]', '', feature_name)
        clean_feature_name = clean_feature_name.replace(' ', '_').lower()
        class_name = f"e2e.{clean_feature_name}"
        
        feature_groups[class_name].append(scenario)
    
    # Create XML structure
    testsuites = ET.Element('testsuites')
    
    total_tests = 0
    
    for class_name, scenarios in feature_groups.items():
        testsuite = ET.Element('testsuite')
        testsuite.set('name', class_name)
        testsuite.set('tests', str(len(scenarios)))
        testsuite.set('failures', '0')
        testsuite.set('errors', '0')
        testsuite.set('skipped', str(len(scenarios)))
        testsuite.set('time', '0.0')
        
        for scenario in scenarios:
            testcase = ET.Element('testcase')
            
            # Clean scenario name
            scenario_name = scenario['scenario']
            clean_scenario_name = re.sub(r'[^\w\s-]', '', scenario_name)
            
            testcase.set('name', clean_scenario_name)
            testcase.set('classname', class_name)
            testcase.set('time', '0.0')
            
            skipped = ET.Element('skipped')
            skipped.set('message', f"Test was skipped. Feature: {scenario['feature']}")
            testcase.append(skipped)
            
            testsuite.append(testcase)
            total_tests += 1
        
        testsuites.append(testsuite)
    
    testsuites.set('tests', str(total_tests))
    testsuites.set('failures', '0')
    testsuites.set('errors', '0')
    testsuites.set('skipped', str(total_tests))
    
    # Write output file
    xml_str = ET.tostring(testsuites, encoding='utf-8')
    pretty_xml = minidom.parseString(xml_str).toprettyxml(indent='    ')
    
    with open(output_file, 'w', encoding='utf-8') as f:
        f.write(pretty_xml)
    
    print(f"\nCreated skipped E2E XML with {total_tests} tests across {len(feature_groups)} features")
    print(f"Output saved to: {output_file}")
    
    # Print breakdown
    print("\nFeature breakdown:")
    for class_name, scenarios in sorted(feature_groups.items()):
        print(f"  {class_name}: {len(scenarios)} scenarios")


def main():
    if len(sys.argv) < 3:
        print("Usage: python3 create_skipped_e2e.py <features_directory> <output_xml_file>")
        print("Example: python3 create_skipped_e2e.py ./bdd/src/features junit_e2e_skipped.xml")
        sys.exit(1)
    
    features_dir = sys.argv[1]
    output_file = sys.argv[2]
    
    create_skipped_e2e_xml(features_dir, output_file)


if __name__ == "__main__":
    main()