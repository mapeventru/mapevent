use lazy_static::lazy_static;
use regex::Regex;

pub fn check_name(name: &str) -> Result<(), String> {
    check_not_empty(name)?;
    check_length(name)?;
    check_regex_match(name)?;
    check_no_crlf(name)?;
    check_consecutive_spec_symbols(name)?;
    check_contains_at_least_one_symbol(name)
}

pub fn is_valid_name(name: &str) -> bool {
    check_name(name).is_ok()
}

lazy_static! {
    static ref NAME_REGEX: Regex =
        // Regex::new(r"^([a-zA-Z]){2,32}$").expect("failed to compile name regex");
        Regex::new(r"^[\p{L}][\p{L}\s'-]+[\p{L}]$").expect("failed to compile name regex");
}

fn check_not_empty(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("Name cannot be empty".to_string());
    }
    Ok(())
}

fn check_length(name: &str) -> Result<(), String> {
    if name.trim().len() < 2 {
        return Err("Name is too short".to_string());
    }
    if name.len() > 128 {
        return Err("Name is too long".to_string());
    }
    Ok(())
}

fn check_regex_match(name: &str) -> Result<(), String> {
    if !NAME_REGEX.is_match(name) {
        return Err("Name contains invalid characters or format".to_string());
    }
    Ok(())
}

fn check_no_crlf(name: &str) -> Result<(), String> {
    if name.contains('\n') || name.contains('\r') {
        return Err("Name contains LF and/or CR".to_string());
    }
    Ok(())
}

fn check_consecutive_spec_symbols(name: &str) -> Result<(), String> {
    if name.contains("  ") || name.contains("--") || name.contains("''") {
        return Err("Name contains consecutive special characters".to_string());
    }
    Ok(())
}

fn check_contains_at_least_one_symbol(name: &str) -> Result<(), String> {
    if !name.chars().any(|c| c.is_alphabetic()) {
        return Err("Name must contain at least one character".to_string());
    }
    Ok(())
}
