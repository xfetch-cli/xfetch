pub(in crate::cli::tui::fields::draft) fn cycle_tri_state(
    value: Option<bool>,
    delta: isize,
) -> Option<bool> {
    let mut index = match value {
        None => 0,
        Some(true) => 1,
        Some(false) => 2,
    } as isize;
    index = (index + delta).rem_euclid(3);
    match index {
        0 => None,
        1 => Some(true),
        _ => Some(false),
    }
}

pub(in crate::cli::tui::fields::draft) fn cycle_choice(
    current: Option<String>,
    choices: &[&str],
    delta: isize,
) -> Option<String> {
    let len = choices.len() as isize;
    let index = current
        .as_deref()
        .and_then(|value| choices.iter().position(|choice| *choice == value));
    let next = match index {
        Some(index) => (index as isize + delta).rem_euclid(len) as usize,
        None if delta < 0 => (len - 1) as usize,
        None => 0,
    };
    Some(choices[next].to_string())
}
