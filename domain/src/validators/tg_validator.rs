use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref TG_USERNAME_REGEX: Regex =
        Regex::new(r"^@([a-zA-Z0-9_]){5,32}$").expect("failed to compile tg username regex");
}

pub fn is_valid_tg_account(tg_account: &str) -> bool {
    TG_USERNAME_REGEX.is_match(tg_account)
}
