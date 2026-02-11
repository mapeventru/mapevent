#[cfg(test)]
mod unit_tests {
    use domain::validators::phone_validator::is_valid_phone_number;

    #[test]
    fn test_valid_phone_numbers() {
        assert_eq!(is_valid_phone_number("+7 123-456-7890"), true);
    }

    #[test]
    fn test_invalid_phone_numbers() {
        assert_eq!(is_valid_phone_number("123-456-7890"), false);
        assert_eq!(is_valid_phone_number("+1 123-456-7890"), false);
        assert_eq!(is_valid_phone_number("+7(123)456-7890"), false);
        assert_eq!(is_valid_phone_number("1234567890"), false);
        assert_eq!(is_valid_phone_number("+447700900000"), false);
        assert_eq!(is_valid_phone_number("+7123-456-7890"), false);
        assert_eq!(is_valid_phone_number("+7 1234567890"), false);
        assert_eq!(is_valid_phone_number("+7 123-456-789"), false);
        assert_eq!(is_valid_phone_number("+7  123-456-7890"), false);
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(is_valid_phone_number(""), false);
    }
}
