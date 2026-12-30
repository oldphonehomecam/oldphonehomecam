use super::code_format::{format_link_code, group_secret, link_code_len, safe_return_url, totp_digits};

#[test]
fn formats_link_codes() {
    assert_eq!(format_link_code(""), "");
    assert_eq!(format_link_code("5wtd"), "5WTD");
    assert_eq!(format_link_code("5wtdfvbc"), "5WTD-FVBC");
    assert_eq!(format_link_code("5wtd fvbc extra"), "5WTD-FVBC");
    assert_eq!(format_link_code("5WTD-FVBC"), "5WTD-FVBC");
    assert_eq!(link_code_len("5WTD-FVBC"), 8);
    assert_eq!(link_code_len("5WT"), 3);
}

#[test]
fn groups_secrets_and_digits() {
    assert_eq!(group_secret("JBSWY3DPEHPK3PXP"), "JBSW Y3DP EHPK 3PXP");
    assert_eq!(group_secret("ABCDE"), "ABCD E");
    assert_eq!(totp_digits("123 456"), "123456");
    assert_eq!(totp_digits(" 08-18-04 "), "081804");
}

#[test]
fn validates_return_urls() {
    assert_eq!(
        safe_return_url("http://192.168.1.5:8766/settings#home_auth=abc"),
        Some("http://192.168.1.5:8766/settings")
    );
    assert_eq!(
        safe_return_url("https://home.example/settings"),
        Some("https://home.example/settings")
    );
    assert_eq!(safe_return_url("javascript:alert(1)"), None);
    assert_eq!(safe_return_url(""), None);
}
