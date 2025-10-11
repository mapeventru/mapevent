#[cfg(test)]
mod unit_tests {
    use domain::validators::email_validator::is_valid_email;

    #[test]
    fn test_valid_emails() {
        assert!(is_valid_email("test@example.com"));
        assert!(is_valid_email("with_underline@yahoo.com"));
        assert!(is_valid_email("test.user@example.co.uk"));
        assert!(is_valid_email("long.email.address@sub.domain.example.com"));
        assert!(is_valid_email("1234567890@example.com"));
        assert!(is_valid_email("firstname.lastname@example.com"));
        assert!(is_valid_email("test@subdomain.example.com"));
    }

    #[test]
    fn test_invalid_emails() {
        assert!(!is_valid_email(""));
        assert!(!is_valid_email("123"));
        assert!(!is_valid_email("abc"));
        assert!(!is_valid_email("@"));
        assert!(!is_valid_email("invalid-email"));
        assert!(!is_valid_email("invalid-email@"));
        assert!(!is_valid_email("invalid-email@."));
        assert!(!is_valid_email("@example.com"));
        assert!(!is_valid_email("test@.com"));
        assert!(!is_valid_email("test@example..com"));
        assert!(!is_valid_email("test@example"));
        assert!(!is_valid_email("test @example.com"));
        assert!(!is_valid_email("test\n@example.com"));
        assert!(!is_valid_email("test@example.com\n"));
        assert!(!is_valid_email("test@example.com "));
        assert!(!is_valid_email("test..user@example.com"));
    }
}
