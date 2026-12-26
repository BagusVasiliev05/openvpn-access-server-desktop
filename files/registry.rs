//! Windows registry read helpers for Openvpn Access Server Desktop.

pub const APP_KEY: &str = "Software\\Openvpn\\Openvpn Access Server Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Openvpn Access Server Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Openvpn Access Server Desktop") },
        RegValue { name: "Version",     value: String::from("v4.0.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Openvpn Access Server Desktop") },
        RegValue { name: "Publisher",       value: String::from("Openvpn") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Openvpn Access Server Desktop\\uninstall.exe\"") },
    ]
}
