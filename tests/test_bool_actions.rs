use clap::Parser;
use clap_fmt::FmtArgs;
use serde::Serialize;

// Test SetTrue vs SetFalse actions
#[derive(Parser, Debug, Serialize)]
struct CliWithBoolActions {
    #[arg(long, action = clap::ArgAction::SetTrue)]
    enable: bool,

    #[arg(long, action = clap::ArgAction::SetFalse)]
    disable: bool,

    #[arg(long)]
    normal: bool,
}

#[test]
fn test_bool_actions_set_true() {
    let cli = CliWithBoolActions {
        enable: true,
        disable: false, // SetFalse: false value means flag WAS provided
        normal: true,
    };

    let result = cli.to_args();
    assert_eq!(result, vec!["--enable", "--disable", "--normal"]);
}

#[test]
fn test_bool_actions_set_false() {
    let cli = CliWithBoolActions {
        enable: false,
        disable: true, // For SetFalse, true means flag was NOT provided (default)
        normal: false,
    };

    let result = cli.to_args();
    assert_eq!(result, Vec::<String>::new());
}

#[test]
fn test_bool_mixed() {
    let cli = CliWithBoolActions {
        enable: true,
        disable: true,
        normal: false,
    };

    let result = cli.to_args();
    assert_eq!(result, vec!["--enable"]);
}