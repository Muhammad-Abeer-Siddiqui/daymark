use serde::Serialize;

pub const APP_NAME: &str = "DAYMARK";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseHealth {
    pub connected: bool,
    pub schema_version: u32,
    pub journal_mode: String,
    pub foreign_keys: bool,
}
