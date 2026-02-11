#[cfg(test)]
mod unit_tests {
    use domain::validators::user_name_validator::is_valid_name;

    #[test]
    fn test_valid_names() {
        assert!(is_valid_name("username"));
        assert!(is_valid_name("Michael"));
        assert!(is_valid_name("abc"));
        assert!(is_valid_name("user"));
        assert!(is_valid_name("Антон"));
        assert!(is_valid_name("O'Keefe"));
        assert!(is_valid_name("user-name"));
        assert!(is_valid_name("thischaractersusernamethatpassyethischaractersusernamethatpassyethischaractersusernamethatpassyethischaractersusernamethatpassye"));
    }

    #[test]
    fn test_invalid_names() {
        assert!(!is_valid_name("Bo"));
        assert!(!is_valid_name(""));
        assert!(!is_valid_name("A"));
        assert!(!is_valid_name("b"));
        assert!(!is_valid_name("123"));
        assert!(!is_valid_name("john_doe"));
        assert!(!is_valid_name("12345"));
        assert!(!is_valid_name("123456"));
        assert!(!is_valid_name("johndoe123"));
        assert!(!is_valid_name("john_doe123"));
        assert!(!is_valid_name("username123"));
        assert!(!is_valid_name("1234"));
        assert!(!is_valid_name("!#$%&'*+-/=?^_`{|}~"));
        assert!(!is_valid_name("user\nname"));
        assert!(!is_valid_name("user.name"));
        assert!(!is_valid_name("thischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpassnotthischaractersusernamethatpass"));
    }
}
