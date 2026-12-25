//! Local date/time formatting without spawning `date` on Unix platforms.

#[cfg(unix)]
pub fn local_datetime_string() -> Option<String> {
    use std::mem::MaybeUninit;

    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    let time = seconds as libc::time_t;
    let mut tm = MaybeUninit::<libc::tm>::uninit();
    let ptr = unsafe { libc::localtime_r(&time, tm.as_mut_ptr()) };
    if ptr.is_null() {
        return None;
    }
    let tm = unsafe { tm.assume_init() };
    Some(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    ))
}
