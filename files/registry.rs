//! Windows registry read helpers for Slate Digital Virtual Mix Rack.

pub const APP_KEY: &str = "Software\\Slate\\Slate Digital Virtual Mix Rack";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Slate Digital Virtual Mix Rack";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Slate Digital Virtual Mix Rack") },
        RegValue { name: "Version",     value: String::from("v4.9.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Slate Digital Virtual Mix Rack") },
        RegValue { name: "Publisher",       value: String::from("Slate") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Slate Digital Virtual Mix Rack\\uninstall.exe\"") },
    ]
}
