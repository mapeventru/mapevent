use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref NAME_REGEX: Regex =
        // Regex::new(r"^([a-zA-Z]){2,32}$").expect("failed to compile name regex");
        Regex::new(r"^[\p{L}][\p{L}\s'-]+[\p{L}]$").expect("failed to compile name regex");
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("Name cannot be empty".to_string());
    }

    if name.trim().len() < 2 {
        return Err("Name is too short".to_string());
    }
    if name.len() > 128 {
        return Err("Name is too long".to_string());
    }

    if !NAME_REGEX.is_match(name) {
        return Err("Name contains invalid characters or format".to_string());
    }

    if name.contains('\n') || name.contains('\r') {
        return Err("Name contains LF and/or CR".to_string());
    }

    if name.contains("  ") || name.contains("--") || name.contains("''") {
        return Err("Name contains consecutive special characters".to_string());
    }

    if !name.chars().any(|c| c.is_alphabetic()) {
        return Err("Name must contain at least one character".to_string());
    }

    Ok(())
}

pub fn is_valid_name(name: &str) -> bool {
    check_name(name).is_ok()
}
