//! Windows registry read helpers for Boxcryptor Business Individual Legacy.

pub const APP_KEY: &str = "Software\\Boxcryptor\\Boxcryptor Business Individual Legacy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Boxcryptor Business Individual Legacy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Boxcryptor Business Individual Legacy") },
        RegValue { name: "Version",     value: String::from("v4.0.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Boxcryptor Business Individual Legacy") },
        RegValue { name: "Publisher",       value: String::from("Boxcryptor") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Boxcryptor Business Individual Legacy\\uninstall.exe\"") },
    ]
}
