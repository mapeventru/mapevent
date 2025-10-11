#!/usr/bin/env python3

import xml.etree.ElementTree as ET
import re
import sys
from collections import defaultdict


def use_case_converter(testsuite_groups, match, testcase):
    _, class_name, rest_of_name = match.groups()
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


def validators_converter():
    pass


def entities_converter():
    pass


def convert_junit_xml(input_file, output_file):
    #                      unit::use_cases::ad_agent_request_use_cases::unit_tests::test_create_ad_agent_request_incorrect_user_id
    #                      unit::entities::coordinates::unit_tests::test_haversine_1_degree_latitude
    #                      unit::validators::tg_validator::unit_tests::test_valid_emails
    #                      unit::validators::user_name_validator::unit_tests::test_invalid_names
    matches_converters = [(r'^([^:]+)::use_cases::(.+?)_use_cases::unit_tests::(.+)$', use_case_converter), 
                          (r'^([^:]+)::validators::(.+?)_validator::unit_tests::(.+)$', use_case_converter), 
                          (r'^([^:]+)::entities::([^:]+)::unit_tests::(.+)$', use_case_converter)]
    try:
        tree = ET.parse(input_file)
        root = tree.getroot()
        testsuites_attrib = root.attrib.copy()
        new_root = ET.Element("testsuites", testsuites_attrib)
        testsuite_groups = defaultdict(list)
        for testsuite in root.findall(".//testsuite"):
            for testcase in testsuite.findall(".//testcase"):
                original_name = testcase.get("name", "")
                for (match_format, converter) in matches_converters:
                    match = re.match(match_format, original_name)
                    if not match:
                        continue
                    converter(testsuite_groups, match, testcase)
                    break
        testsuite_items = sorted(list(testsuite_groups.items()), key=lambda e: e[0])
        for class_name, testcases in testsuite_items:
            testsuite = ET.Element("testsuite")
            testsuite.set("name", class_name)
            testsuite.set("tests", str(len(testcases)))
            testsuite.set("disabled", "0")
            testsuite.set("errors", "0")
            testsuite.set("failures", "0")
            for testcase in testcases:
                testsuite.append(testcase)
            new_root.append(testsuite)
        total_tests = sum(len(testcases) for testcases in testsuite_groups.values())
        new_root.set("tests", str(total_tests))
        tree = ET.ElementTree(new_root)

        from xml.dom import minidom
        xml_str = ET.tostring(new_root, encoding="utf-8")
        pretty_xml = minidom.parseString(xml_str).toprettyxml(indent="    ")
        
        with open(output_file, "w", encoding="utf-8") as f:
            f.write(pretty_xml)
        
        print(f"Conversion complete. Output saved to: {output_file}")
        print(f"Total testsuites created: {len(testsuite_groups)}")
        print(f"Total tests: {total_tests}")
        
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