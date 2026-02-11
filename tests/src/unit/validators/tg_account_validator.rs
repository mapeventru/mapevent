#[cfg(test)]
mod unit_tests {
    use domain::validators::tg_validator::is_valid_tg_account;

    #[test]
    fn test_valid_emails() {
        assert_eq!(is_valid_tg_account("@12345"), true);
        assert_eq!(is_valid_tg_account("@username"), true);
        assert_eq!(is_valid_tg_account("@john_doe"), true);
        assert_eq!(is_valid_tg_account("@johndoe123"), true);
        assert_eq!(is_valid_tg_account("@john_doe123"), true);
        assert_eq!(
            is_valid_tg_account("@32_characters_username_that_pass"),
            true
        );
    }

    #[test]
    fn test_invalid_emails() {
        assert_eq!(is_valid_tg_account(""), false);
        assert_eq!(is_valid_tg_account("123"), false);
        assert_eq!(is_valid_tg_account("abc"), false);
        assert_eq!(is_valid_tg_account("123456"), false);
        assert_eq!(is_valid_tg_account("username"), false);
        assert_eq!(is_valid_tg_account("username123"), false);
        assert_eq!(is_valid_tg_account("@"), false);
        assert_eq!(is_valid_tg_account("@user"), false);
        assert_eq!(is_valid_tg_account("@1234"), false);
        assert_eq!(is_valid_tg_account("@!#$%&'*+-/=?^_`{|}~"), false);
        assert_eq!(is_valid_tg_account("@user\nname"), false);
        assert_eq!(is_valid_tg_account("@user.name"), false);
        assert_eq!(is_valid_tg_account("@user-name"), false);
        assert_eq!(
            is_valid_tg_account("@_more_than_32_characters_username"),
            false
        );
    }
}
