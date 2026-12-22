//! Windows registry read helpers for Plugin Alliance Brainworx Bx Console Neve Vxs.

pub const APP_KEY: &str = "Software\\Plugin\\Plugin Alliance Brainworx Bx Console Neve Vxs";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plugin Alliance Brainworx Bx Console Neve Vxs";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plugin Alliance Brainworx Bx Console Neve Vxs") },
        RegValue { name: "Version",     value: String::from("v1.1.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plugin Alliance Brainworx Bx Console Neve Vxs") },
        RegValue { name: "Publisher",       value: String::from("Plugin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plugin Alliance Brainworx Bx Console Neve Vxs\\uninstall.exe\"") },
    ]
}
