use crate::locales::lang::Lang;
use crate::locales::preference::preferred_language;

#[test]
fn saved_choice_wins_and_browser_preferences_keep_their_order() {
    assert_eq!(preferred_language(Some("pt-BR"), ["de-DE", "fr"]), Lang::Pt);
    assert_eq!(preferred_language(Some("pt"), ["de-DE", "fr"]), Lang::Pt);
    assert_eq!(preferred_language(Some("pt-PT"), ["de-DE", "fr"]), Lang::Pt);
    assert_eq!(preferred_language(Some("es,en"), ["de-DE"]), Lang::Es);
    assert_eq!(preferred_language(Some("ja"), ["it-IT", "ES-mx", "de"]), Lang::Es);
    assert_eq!(preferred_language(None, ["pt-PT", "en"]), Lang::Pt);
    assert_eq!(preferred_language(None, ["ja", "it"]), Lang::En);
}

#[test]
fn plural_rules_allow_zero_only_in_french() {
    for lang in Lang::ALL {
        assert!(lang.one(1));
        assert!(!lang.one(2));
        assert_eq!(lang.one(0), lang == Lang::Fr);
    }
}

#[test]
fn all_five_languages_have_localized_tables_and_calendars() {
    let en = Lang::En.words();
    for lang in Lang::ALL {
        let w = lang.words();
        assert!(!w.dates.decimal_sep.is_empty());
        assert!(!w.dates.thousands_sep.is_empty());
        assert_eq!(w.dates.months_long.len(), 12);
        assert_eq!(w.dates.months_short.len(), 12);
        assert_eq!(w.dates.weekdays_long.len(), 7);
        assert_eq!(w.dates.weekdays_short.len(), 7);
        if lang != Lang::En {
            assert_ne!(w.start.turn_an_old_phone_into, en.start.turn_an_old_phone_into);
            assert_ne!(w.health.things_to_check, en.health.things_to_check);
            assert_ne!(w.login.owner_password, en.login.owner_password);
            assert_ne!(w.dates.weekdays_long[0], en.dates.weekdays_long[0]);
            assert_ne!(w.dates.months_long[0], en.dates.months_long[0]);
        }
    }
}
