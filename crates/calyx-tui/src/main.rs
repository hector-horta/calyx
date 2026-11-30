mod activity;
mod album_view;
mod app;
mod artwork;
mod audio_pipeline;
mod bg_events;
mod cli;
mod dancer_figure;
mod eq_picker;
mod gapless;
mod hint_fit;
mod hints;
mod labels;
mod list_actions;
mod list_kind;
mod listening_sync;
mod logging;
mod login;
mod messages;
mod messages_picker;
mod messages_radio;
mod navigation;
mod notice;
mod notice_tone;
mod now_playing_sync;
mod os_media;
#[cfg(windows)]
mod os_media_identity;
#[cfg(target_os = "macos")]
mod os_media_macos;
#[cfg(windows)]
mod os_media_window;
mod picker;
mod picker_texts;
mod playback;
mod player_big_title;
mod player_spectrum;
mod player_state;
mod player_status;
mod player_track;
mod playlist_remove;
mod radio;
mod search_input;
mod seek;
mod spinner;
mod tasks;
mod ui;
mod ui_dancer;
mod ui_eq;
mod ui_help;
mod ui_lists;
mod ui_lyrics;
mod ui_picker;
mod ui_player;
mod update_install;
mod version_badge;
mod vibe;
mod zones;

use anyhow::{Context, Result};
use calyx_core::SectionType;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = cli::Cli::parse(&args);
    if cli.version {
        println!("calyx {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if cli.check {
        return Ok(());
    }
    if logging::init().is_some() {
        tracing::info!(
            version = env!("CARGO_PKG_VERSION"),
            os = std::env::consts::OS,
            pid = std::process::id(),
            "calyx started"
        );
    }
    if let Some(name) = &cli.login {
        let Some(browser) = calyx_core::browser_choice::named(name) else {
            let known = calyx_core::browser_choice::known_names().join(", ");
            anyhow::bail!("browser '{name}' is unknown or not installed (options: {known})");
        };
        calyx_core::browser_choice::prefer(browser);
    }
    // Built before raw mode, so a startup error prints on a normal terminal.
    let mut app =
        app::TuiApp::new(cli.storefront.as_deref()).context("Failed to initialize TuiApp")?;
    app.restore_listening();
    // The binary replaced by the last update is no longer running.
    calyx_core::self_update::remove_old_binary();
    if cli.login.is_some() {
        app.begin_login();
    }
    if cli.update_check {
        version_badge::start_check();
    }
    if cli.now_playing {
        app.now_playing = now_playing_sync::Publisher::start();
    }

    install_panic_hook();
    enable_raw_mode().context("Failed to enable raw mode")?;
    let res = match execute!(io::stdout(), EnterAlternateScreen)
        .context("Failed to enter alternate screen")
        .and_then(|_| {
            Terminal::new(CrosstermBackend::new(io::stdout()))
                .context("Failed to create Ratatui terminal")
        }) {
        Ok(mut terminal) => run_event_loop(&mut terminal, &mut app),
        Err(e) => Err(e),
    };
    restore_terminal();
    // Whatever changed in the last second is not lost on a clean exit.
    app.save_listening(true);

    if let Err(err) = res {
        tracing::error!(error = ?err, "calyx stopped on an error");
        eprintln!("Calyx encountered an error: {err:?}");
    }
    tracing::info!("calyx exiting");
    Ok(())
}

/// Leaves raw mode and the alternate screen; errors are ignored (best effort).
fn restore_terminal() {
    disable_raw_mode().ok();
    execute!(io::stdout(), LeaveAlternateScreen, crossterm::cursor::Show).ok();
}

/// A panic on the main thread ends calyx: the terminal is restored before
/// the default message prints. One on a helper thread (a task, the Linux
/// media-controls service) does not: it is only logged, and the screen stays.
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let main = std::thread::current().name() == Some("main");
        tracing::error!(%info, main, "panic");
        if main {
            restore_terminal();
            previous(info);
        }
    }));
}

fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut app::TuiApp,
) -> Result<()> {
    // Nothing in this loop awaits the network: remote work runs on tasks
    // (see tasks.rs) and comes back through poll_bg_events.
    while !app.should_quit {
        app.poll_bg_events();
        app.check_auto_advance();
        app.handle_media_keys();
        app.sync_now_playing();
        app.save_listening(false);
        terminal.draw(|f| ui::render(f, app))?;

        if !event::poll(Duration::from_millis(50))? {
            continue;
        }
        let Event::Key(key_event) = event::read()? else {
            continue;
        };
        if key_event.kind != KeyEventKind::Press {
            continue;
        }

        if app.is_editing {
            match search_input::edit(&mut app.search_input, key_event) {
                search_input::SearchEdit::Submit if app.vibe_editing => {
                    app.is_editing = false;
                    app.submit_vibe();
                }
                search_input::SearchEdit::Submit => {
                    app.is_editing = false;
                    app.start_search();
                }
                search_input::SearchEdit::Leave => {
                    app.is_editing = false;
                    app.vibe_editing = false;
                }
                search_input::SearchEdit::Typing => {}
            }
            continue;
        }

        if app.picker.is_some() {
            app.picker_key(key_event.code);
            continue;
        }
        if app.eq_picker.is_some() {
            app.eq_picker_key(key_event.code);
            continue;
        }

        match key_event.code {
            KeyCode::Char('q') => app.should_quit = true,
            KeyCode::Char('V') => app.update_key(),
            KeyCode::Char('m') => app.open_playlist_picker(),
            KeyCode::Char('e') => app.open_eq_picker(),
            KeyCode::Char('/') => app.is_editing = true,
            KeyCode::Char('a') => app.enqueue_selected_back(),
            KeyCode::Char('A') => app.enqueue_visible_list(),
            KeyCode::Char('o') => app.toggle_album(),
            KeyCode::Char('f') => app.add_selected_album_to_library(),
            KeyCode::Char('n') => app.enqueue_selected_next(),
            KeyCode::Char('d') => app.remove_selected_from_queue(),
            KeyCode::Char('c') => app.clear_current_list(),
            KeyCode::Char('y') | KeyCode::Char('Y') => app.toggle_phonetic_mode(),
            KeyCode::Char('s') => {
                app.toggle_shuffle();
            }
            KeyCode::Char('r') => {
                app.toggle_repeat();
            }
            KeyCode::Char('l') | KeyCode::Char('L') => app.toggle_language(),
            KeyCode::Char('1') => app.open_home(),
            KeyCode::Char('2') => app.open_section(
                app::ActiveView::New,
                SectionType::NewReleases,
                messages::ListKind::NewReleases,
            ),
            KeyCode::Char('3') => app.open_stations(),
            KeyCode::Char('R') => app.start_song_radio(),
            KeyCode::Char('v') => app.open_vibe_prompt(),
            KeyCode::Char('4') => app.sync_library(),
            KeyCode::Char('5') => app.sync_playlists(),
            KeyCode::Char('p') | KeyCode::Char('P') => app.play_all(),
            KeyCode::Char('?') => {
                app.active_view = app::ActiveView::Help;
                app.say(messages::Msg::HelpOpened);
            }
            KeyCode::Char('>') | KeyCode::Char('.') => app.skip_next(),
            KeyCode::Char('<') | KeyCode::Char(',') => app.play_previous(),
            KeyCode::Tab => app.toggle_view(),
            KeyCode::Char('u') => app.begin_login(),
            KeyCode::Down | KeyCode::Char('j') => app.next_track(),
            KeyCode::Up | KeyCode::Char('k') => app.previous_track(),
            KeyCode::Left => app.seek_by(seek::SEEK_STEP, true),
            KeyCode::Right => app.seek_by(seek::SEEK_STEP, false),
            KeyCode::Enter => app.play_selected(),
            KeyCode::Char(' ') => app.toggle_pause(),
            KeyCode::Char('+') | KeyCode::Char('=') => app.adjust_volume(0.05),
            KeyCode::Char('-') => app.adjust_volume(-0.05),
            _ => {}
        }
    }
    Ok(())
}
