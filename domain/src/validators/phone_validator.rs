use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref PHONE_REGEX: Regex =
        Regex::new(r"^\+7\s\d{3}-\d{3}-\d{4}$").expect("Failed to compile phone regex");
}

pub fn is_valid_phone_number(phone_number: &str) -> bool {
    PHONE_REGEX.is_match(phone_number)
}
