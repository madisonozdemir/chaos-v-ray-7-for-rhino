//! Minimal command-line interface for the Chaos V Ray 7 For Rhino helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Chaos V Ray 7 For Rhino v3.7.14 - Windows helper\n\
     \n\
     USAGE:\n\
         chaos-v-ray-7-for-rhino-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Chaos V Ray 7 For Rhino\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Chaos V Ray 7 For Rhino and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
