use crate::app::{ActiveView, PhoneticMode, TuiApp};
use crate::hint_fit::{Hint, fit};
use crate::hints::{LABEL_STYLE, hint, hint_bar, tab, tab_bar};
use crate::ui_lists::{render_playlists, render_queue, render_tracks};
use crate::ui_player::render_player_panel;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph},
};

pub fn render(frame: &mut Frame<'_>, app: &TuiApp) {
    let [search_area, central_area, player_area] = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(12),
        ])
        .areas(frame.area());
    let l = app.language;
    let nav_line = tab_bar(vec![
        tab("1", l.nav_home(), app.active_view == ActiveView::Home),
        tab("2", l.nav_new(), app.active_view == ActiveView::New),
        tab("3", l.nav_radio(), app.active_view == ActiveView::Radio),
        tab("4", l.nav_library(), app.active_view == ActiveView::Library),
        tab(
            "5",
            l.nav_playlists(),
            app.active_view == ActiveView::Playlists,
        ),
        tab("Tab", l.nav_queue(), app.active_view == ActiveView::Queue),
        tab("L", l.nav_lang(), false),
    ]);

    let search_text = if app.is_editing && app.vibe_editing && app.search_input.is_empty() {
        format!(" 🌀 █ {}", l.vibe_example())
    } else if app.is_editing && app.vibe_editing {
        format!(" 🌀 {}█", app.search_input)
    } else if app.is_editing {
        format!(" 🔍 {}█", app.search_input)
    } else if app.search_input.is_empty() {
        l.search_placeholder().to_string()
    } else {
        format!(" 🔍 {}", app.search_input)
    };

    let mut top_actions = Vec::new();
    if !app.is_logged_in() {
        top_actions.push(hint(
            "u",
            l.nav_login(),
            Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ));
    }
    top_actions.push(tab("?", l.nav_help(), app.active_view == ActiveView::Help));
    let help_line = tab_bar(top_actions).alignment(Alignment::Right);

    let top_block = Block::default()
        .borders(Borders::ALL)
        .title_top(crate::version_badge::title(app.language, app.update))
        .title_top(help_line);

    frame.render_widget(
        Paragraph::new(search_text)
            .style(if app.is_editing {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::White)
            })
            .block(top_block),
        search_area,
    );

    match app.active_view {
        ActiveView::Help => crate::ui_help::render_help(frame, central_area, app, nav_line),
        _ => render_central_with_lyrics(frame, central_area, app, nav_line),
    }
    render_player_panel(frame, player_area, app);
    crate::ui_picker::render_picker(frame, app);
    crate::ui_eq::render_eq_picker(frame, app);
}

fn render_central_with_lyrics(
    frame: &mut Frame<'_>,
    area: Rect,
    app: &TuiApp,
    nav_line: Line<'static>,
) {
    let l = app.language;
    let phonetic = match app.phonetic_mode {
        PhoneticMode::Dual => l.btn_phonetic_dual(),
        PhoneticMode::Phonetic => l.btn_phonetic_only(),
        PhoneticMode::Original => l.btn_phonetic_off(),
    };
    let yellow = Style::new().fg(Color::Yellow);
    let bottom_bar = match app.active_view {
        ActiveView::Playlists => hint_bar(&[
            ("Enter", l.btn_open(), LABEL_STYLE),
            ("p", l.btn_play_list(), LABEL_STYLE),
        ]),
        ActiveView::Radio => hint_bar(&[("Enter", l.btn_play(), LABEL_STYLE)]),
        ActiveView::Queue => hint_bar(&[
            ("d", l.btn_remove_track(), LABEL_STYLE),
            ("y", phonetic, yellow),
            ("c", l.btn_clear_all(), LABEL_STYLE),
        ]),
        // Most used first: in very narrow terminals the last hints are dropped.
        _ => {
            use crate::labels as lb;
            let (album, album_short) = album_key_labels(app);
            let mut items = vec![
                Hint::new("a", l.btn_enqueue()).short(lb::enqueue_short(l)),
                Hint::new("n", l.btn_next_in_queue()).short(lb::play_next_short(l)),
                Hint::new("R", lb::song_radio(l)).short("Radio"),
                Hint::new("p", l.btn_play_list()).short(lb::play_list_short(l)),
                Hint::new("o", album).short(album_short),
                Hint::new("m", lb::to_playlist(l)).short("+Playlist"),
                Hint::new("f", lb::album_to_library(l)),
                Hint::new("y", phonetic).style(yellow),
                Hint::new("c", l.btn_clear_all()),
            ];
            if app.can_remove_from_open_playlist() {
                items.insert(6, Hint::new("d", lb::remove_from_playlist(l)));
            }
            fit(&items, area.width.saturating_sub(2) as usize)
        }
    };
    // List messages replace the key hints while they are relevant.
    let width = area.width.saturating_sub(2) as usize;
    let bottom = crate::zones::list_line(&app.zones.list, &app.activity, width);
    let outer = Block::default()
        .borders(Borders::ALL)
        .title_top(nav_line)
        .title_bottom(bottom.unwrap_or(bottom_bar));
    let inner = outer.inner(area);
    frame.render_widget(outer, area);
    let [list_area, lyrics_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .areas(inner);
    match app.active_view {
        ActiveView::Queue => render_queue(frame, list_area, app),
        ActiveView::Playlists => render_playlists(frame, list_area, app),
        ActiveView::Radio => crate::ui_lists::render_stations(frame, list_area, app),
        _ => render_tracks(frame, list_area, app),
    }
    crate::ui_lyrics::render_lyrics(frame, lyrics_area, app);
}

/// Labels of the 'o' key, full and short: the album, or "← <view>" / "←"
/// while an album is shown.
fn album_key_labels(app: &TuiApp) -> (&'static str, &'static str) {
    match app.album_back.as_ref().filter(|_| app.showing_album()) {
        Some(saved) => (crate::labels::back_to(app.language, saved.view), "←"),
        None => {
            let album = crate::labels::album(app.language);
            (album, album)
        }
    }
}

pub fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
