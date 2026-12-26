use super::command::build_command;

fn help_for(path: &[&str]) -> String {
    let mut command = build_command(true);
    let mut current = command.find_subcommand_mut(path[0]).expect("subcommand");
    for name in &path[1..] {
        current = current
            .find_subcommand_mut(name)
            .expect("nested subcommand");
    }
    current.render_long_help().to_string()
}

fn has_option(help: &str, flag: &str) -> bool {
    help.lines()
        .any(|line| line.split_whitespace().next() == Some(flag))
}

#[test]
fn subcommand_help_only_lists_relevant_global_flags() {
    let plugin = help_for(&["plugin"]);
    assert!(plugin.contains("--json"));
    assert!(plugin.contains("--offline"));
    assert!(plugin.contains("--config"));
    assert!(!has_option(&plugin, "--gen-config"));
    assert!(!has_option(&plugin, "--daemon"));
    assert!(!has_option(&plugin, "--layout"));
    assert!(!has_option(&plugin, "--template"));

    let install = help_for(&["plugin", "install"]);
    assert!(install.contains("--prebuilt"));
    assert!(install.contains("--sequential"));
    assert!(!has_option(&install, "--gen-config"));
    assert!(!has_option(&install, "--get"));

    let completions = help_for(&["completions"]);
    assert!(!has_option(&completions, "--json"));
    assert!(!has_option(&completions, "--config"));

    let doctor = help_for(&["doctor"]);
    assert!(has_option(&doctor, "--layout"));
    assert!(doctor.contains("Layout name override for the loaded config"));
    assert!(has_option(&doctor, "--theme"));
    assert!(doctor.contains("--network"));
    assert!(!has_option(&doctor, "--gen-config"));
}
