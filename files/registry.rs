//! Windows registry read helpers for Sandra Platinum 32.

pub const APP_KEY: &str = "Software\\Sandra\\Sandra Platinum 32";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sandra Platinum 32";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sandra Platinum 32") },
        RegValue { name: "Version",     value: String::from("v2.4.0") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sandra Platinum 32") },
        RegValue { name: "Publisher",       value: String::from("Sandra") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sandra Platinum 32\\uninstall.exe\"") },
    ]
}
