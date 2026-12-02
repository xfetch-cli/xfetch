use super::super::WORKER_ANIMATED;
use super::super::console::{
    console_hung_up, create_stop_event, daemon_files, enable_vt, remove_files, restore_terminal,
    setup_worker_console, spawn_worker, stop_daemon, stop_requested, worker_mode, write_pid_file,
    write_rows_file,
};
use super::daemon_state;
use super::frame::{build_frame_buffer, move_to_prompt};
use crate::config::Config;
use crate::info::Info;
use crate::plugins::{AnimationFrame, run_logo_animation_plugin};
use crate::ui::frames::load_animation_frames;
use crate::ui::layout;
use crate::ui::logo;
use crate::ui::nodes::prepare_render_tree;
use crate::ui::print::LOGO_INFO_GAP;
use console::strip_ansi_codes;
use crossterm::terminal::size;
use std::io::{IsTerminal, Write, stdout};
use std::time::Duration;

const MIN_FRAME_DELAY_MS: u64 = 1;

fn prepare_frames(
    info: &Info,
    config: &Config,
) -> Option<(Vec<AnimationFrame>, usize, Vec<String>, bool)> {
    if !stdout().is_terminal() {
        return None;
    }

    let nodes = prepare_render_tree(info, &config.modules, config);
    let (ascii_lines, image_printed, ascii_width, _image_height) = logo::get_logo_data(config);

    let term_width = size().map(|(w, _)| w as usize).unwrap_or(80);
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap = console::measure_text_width(LOGO_INFO_GAP) + gap_base;
    let mut available_width = term_width.saturating_sub(ascii_width + gap);
    if available_width < 10 && term_width > 40 {
        available_width = term_width.saturating_sub(ascii_width.max(12));
    }

    let mut content_lines = layout::get_content_lines(&nodes, config, Some(available_width));
    if config.no_color {
        content_lines = content_lines
            .iter()
            .map(|line| strip_ansi_codes(line).to_string())
            .collect();
    }

    let animation_config = config.logo_animation.as_ref()?;
    let plugin_name = animation_config.plugin.as_deref()?;

    let frame_sets = load_animation_frames(animation_config);
    let Ok(mut frames) =
        run_logo_animation_plugin(plugin_name, animation_config, &ascii_lines, frame_sets)
    else {
        return None;
    };

    if frames.is_empty() {
        return None;
    }

    logo::apply_logo_style(&mut frames, config);

    if !config.show_colors || config.no_color {
        for frame in &mut frames {
            frame.lines = frame
                .lines
                .iter()
                .map(|line| strip_ansi_codes(line).to_string())
                .collect();
        }
    }

    Some((frames, ascii_width, content_lines, image_printed))
}

fn run_animated_worker(info: &Info, config: &Config) {
    let Some((frames, ascii_width, content_lines, force_plain_logo)) = prepare_frames(info, config)
    else {
        return;
    };
    let files = daemon_files(false);
    setup_worker_console(&files);
    let event = create_stop_event();

    let mut out = stdout();
    let mut state = daemon_state(&frames, ascii_width, &content_lines, config);
    let mut last_size = size().ok();
    let mut frame_index = 0usize;

    loop {
        if stop_requested(event) || console_hung_up() {
            break;
        }

        let cur_size = match size() {
            Ok(size) => size,
            Err(_) => break,
        };
        if Some(cur_size) != last_size {
            last_size = Some(cur_size);
            state = daemon_state(&frames, ascii_width, &content_lines, config);
        }

        let frame = &frames[frame_index];
        let buffer = build_frame_buffer(frame, &state, &content_lines, config, force_plain_logo);
        if out.write_all(buffer.as_bytes()).is_err() || out.flush().is_err() {
            break;
        }

        std::thread::sleep(Duration::from_millis(
            frame.delay_ms.max(MIN_FRAME_DELAY_MS),
        ));
        frame_index = (frame_index + 1) % frames.len();
    }

    remove_files(&files);
    restore_terminal();
    std::process::exit(0);
}

/// Entry point for `--daemon` (or `daemon: true` in config).
pub fn draw_daemon(info: &Info, config: &Config) {
    if worker_mode() == Some(WORKER_ANIMATED) {
        run_animated_worker(info, config);
        return;
    }
    if !stdout().is_terminal() {
        return;
    }
    let Some((frames, ascii_width, content_lines, force_plain_logo)) = prepare_frames(info, config)
    else {
        return;
    };

    stop_daemon();
    std::thread::sleep(Duration::from_millis(50));

    if !enable_vt() {
        eprintln!("xfetch: daemon mode requires a terminal with ANSI support.");
        return;
    }

    let state = daemon_state(&frames, ascii_width, &content_lines, config);
    let mut out = stdout();
    let buffer = build_frame_buffer(&frames[0], &state, &content_lines, config, force_plain_logo);
    let _ = out.write_all(buffer.as_bytes());
    move_to_prompt(&mut out, &state);
    let _ = out.flush();

    let Some(pid) = spawn_worker(WORKER_ANIMATED) else {
        restore_terminal();
        return;
    };
    let files = daemon_files(false);
    write_pid_file(&files.pid, pid);
    write_rows_file(&files.rows, state.block_height);
}
