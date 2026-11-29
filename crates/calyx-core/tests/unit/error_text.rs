use super::*;

#[test]
fn each_text_exists_in_both_languages() {
    for lang in [Language::Es, Language::En] {
        for text in [
            session_expired(lang, 401),
            login_required(lang),
            no_browser(lang),
            login_window_closed(lang),
            login_timeout(lang),
            release_not_published(lang),
            album_gone(lang),
        ] {
            assert!(!text.is_empty());
        }
    }
    assert!(session_expired(Language::Es, 401).contains("venció"));
    assert!(session_expired(Language::En, 403).contains("expired (HTTP 403)"));
    assert!(login_required(Language::Es).contains("'u'"));
    assert!(release_not_published(Language::Es).contains("reintenta en unos minutos"));
    assert!(release_not_published(Language::En).contains("try again in a few minutes"));
}

#[test]
fn the_ui_language_round_trips() {
    // Only this test touches the global; the others pass the language in.
    set_ui_language(Language::Es);
    assert_eq!(ui_language(), Language::Es);
    set_ui_language(Language::En);
    assert_eq!(ui_language(), Language::En);
}
