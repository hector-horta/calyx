use super::*;

#[test]
fn labels_follow_the_language() {
    assert_eq!(album(Language::Es), "Álbum");
    assert_eq!(album_to_library(Language::En), "Save album");
    assert_eq!(back_to(Language::Es, ActiveView::Library), "← Biblioteca");
    assert_eq!(view_name(Language::Es, ActiveView::Library), "Biblioteca");
    assert_eq!(song_radio(Language::Es), "Crear radio");
    assert_eq!(play_next_short(Language::Es), "Después");
    assert_eq!(play_list_short(Language::En), "▶ All");
    assert_eq!(space_short(Language::Es), "Esp");
}
