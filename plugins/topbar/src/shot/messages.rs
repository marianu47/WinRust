use super::*;

use super::capture::{screenshot_scope, window_shot};
use super::notice::{notice, notice_as};

/// The clipper saved a region (its file is left in `clip::DONE`): say so above the bar for a moment.
pub(crate) unsafe fn clip_notice(bar: HWND) {
    let path = clip::DONE.lock().ok().and_then(|mut d| d.take()).unwrap_or_default();
    notice(bar, &path, saved_text(&path));
}

fn saved_text(path: &str) -> String {
    let n = std::path::Path::new(path).file_name().unwrap_or_default().to_string_lossy();
    if n.is_empty() {
        tr!("topbar.screenshot_taken").to_string()
    } else {
        trf!("topbar.screenshot_saved_3", n = n)
    }
}

/// The screenshot folder got no file. Said whatever the confirmation setting is: the picture may be gone with the next copy.
pub(crate) unsafe fn unsaved_notice(bar: HWND, on_clipboard: bool) {
    let mut msg = tr!("topbar.could_not_save_the_screenshot_to_a_file").to_string();
    if on_clipboard {
        msg = msg + "\n" + tr!("topbar.copied_to_the_clipboard_2");
    }
    say(bar, msg);
}

/// A screen recording ended (how is left in `rec::DONE`): say so above the bar for a moment.
pub(crate) unsafe fn rec_notice(bar: HWND) {
    let Some(result) = rec::DONE.lock().ok().and_then(|mut d| d.take()) else { return };
    match result {
        Ok((path, why, no_mic)) => {
            let n = std::path::Path::new(&path).file_name().unwrap_or_default().to_string_lossy().into_owned();
            let saved = if no_mic {
                trf!("topbar.saved_without_the_microphone", n = n)
            } else {
                trf!("topbar.recording_saved", n = n)
            };
            let mut text = match why {
                // it ended by itself: the file holds only what was recorded until then
                Some(e) => trf!("topbar.the_recording_broke_off", e = e) + "\n" + &saved,
                None => saved,
            };
            if crate::opt(crate::Opt::RecAutoCopy) != 0 {
                text = append_rec_auto_copy(text, crate::hist::copy_file(bar, &path));
            }
            notice_as(bar, &path, text, true);
        }
        Err(e) => say(bar, trf!("topbar.could_not_record_the_screen", e = e)),
    }
}

/// A video only plays; a picture can be edited.
pub(super) fn is_video(file: &std::path::Path) -> bool {
    file.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4"))
}

/// PrtSc pressed (`window`: with Alt): take the screenshot, then say so above the bar for a moment.
pub(crate) unsafe fn screenshot_notice(bar: HWND, window: bool) {
    match if window { window_shot() } else { screenshot_scope(prtsc_primary()) } {
        Some(path) => notice(bar, &path, saved_text(&path)),
        None => say(bar, tr!("topbar.could_not_take_a_screenshot").to_string()),
    }
}

pub(crate) unsafe fn say(bar: HWND, msg: String) {
    KillTimer(bar, 2);
    if show_tip(msg, crate::barmon::left() + crate::barmon::width() / 2, false) {
        SetTimer(bar, 6, 2500, None); // timer 6 hides the tip
    }
}

fn append_rec_auto_copy(text: String, copied: bool) -> String {
    let line = if copied {
        tr!("topbar.copied_to_the_clipboard_2")
    } else {
        tr!("topbar.could_not_copy_it_to_the_clipboard")
    };
    format!("{text}\n{line}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_rec_auto_copy_reports_success_and_failure() {
        let base = "Recording saved".to_string();
        assert_eq!(
            append_rec_auto_copy(base.clone(), true),
            format!("{base}\n{}", tr!("topbar.copied_to_the_clipboard_2"))
        );
        assert_eq!(
            append_rec_auto_copy(base.clone(), false),
            format!("{base}\n{}", tr!("topbar.could_not_copy_it_to_the_clipboard"))
        );
    }
}
