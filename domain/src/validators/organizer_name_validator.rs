use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref NAME_REGEX: Regex =
        Regex::new(r"^([a-zA-Z .\-_0-9]){4,32}$").expect("failed to compile name regex");
}

pub fn is_valid_name(name: &str) -> bool {
    NAME_REGEX.is_match(name)
}
