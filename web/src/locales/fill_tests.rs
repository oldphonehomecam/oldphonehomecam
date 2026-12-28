use crate::locales::fill;
use crate::locales::fill::whole_with;
use crate::locales::lang::Lang;

#[test]
fn placeholders_can_be_reordered_repeated_and_contain_braces() {
    assert_eq!(
        fill(
            "{time} · {name}, {n} / {n}",
            &[("name", &"Entrée {n}"), ("n", &7), ("time", &"13:24")]
        ),
        "13:24 · Entrée {n}, 7 / 7"
    );
}

#[test]
fn whole_numbers_use_each_languages_thousands_separator() {
    assert_eq!(whole_with(999, Lang::En.words().dates.thousands_sep), "999");
    assert_eq!(whole_with(1234, Lang::En.words().dates.thousands_sep), "1,234");
    assert_eq!(whole_with(1_234_567, Lang::Es.words().dates.thousands_sep), "1.234.567");
    assert_eq!(whole_with(1_234_567, Lang::Pt.words().dates.thousands_sep), "1.234.567");
    assert_eq!(whole_with(1_234_567, Lang::De.words().dates.thousands_sep), "1.234.567");
    assert_eq!(
        whole_with(1_234_567, Lang::Fr.words().dates.thousands_sep),
        "1\u{202f}234\u{202f}567"
    );
}
