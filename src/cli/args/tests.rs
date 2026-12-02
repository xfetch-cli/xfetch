use super::*;
use clap::CommandFactory;

// All subcommands have descriptions.
#[test]
fn all_subcommands_have_descriptions() {
    fn walk(command: &clap::Command, path: &str) {
        for subcommand in command.get_subcommands() {
            if subcommand.get_name() == "help" {
                continue;
            }
            assert!(
                subcommand.get_about().is_some(),
                "{path} {} is missing a help description",
                subcommand.get_name()
            );
            walk(subcommand, &format!("{path} {}", subcommand.get_name()));
        }
    }
    walk(&Cli::command(), "xfetch");
}
