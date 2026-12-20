#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod catalog;
mod installer;
mod platform;
mod theme;
mod ui;

use ui::PendingAction;

fn parse_auto_action<I>(args: I) -> Option<PendingAction>
where
    I: IntoIterator<Item = String>,
{
    for arg in args {
        match arg.as_str() {
            "--action=install" => return Some(PendingAction::Install),
            "--action=restore" => return Some(PendingAction::Restore),
            _ => {}
        }
    }
    None
}

fn main() {
    let auto_action = parse_auto_action(std::env::args().skip(1));
    let _ = ui::run(auto_action);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_auto_actions() {
        assert_eq!(
            parse_auto_action(["--action=install".into()]),
            Some(PendingAction::Install)
        );
        assert_eq!(
            parse_auto_action(["--action=restore".into()]),
            Some(PendingAction::Restore)
        );
        assert_eq!(parse_auto_action(["--other".into()]), None);
    }
}
