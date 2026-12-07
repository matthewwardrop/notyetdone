pub mod json;
pub mod todoist;

use std::collections::HashMap;
use std::io::{Read, Write};
use crate::dto::SyncEntityStore;

pub struct ImportContext<'a> {
    pub store: &'a dyn SyncEntityStore,
    pub workspace_id: &'a str,
    pub default_project_id: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ImportResult {
    pub format: String,
    pub tasks_created: usize,
    pub tasks_updated: usize,
    pub projects_created: usize,
    pub projects_updated: usize,
    pub errors: Vec<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub project_colors: HashMap<String, String>,
}

pub struct ExportContext<'a> {
    pub store: &'a dyn SyncEntityStore,
    pub workspace_id: &'a str,
    pub project_id: Option<String>,
    pub include_completed: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExportResult {
    pub format: String,
    pub tasks_exported: usize,
    pub projects_exported: usize,
}

pub trait Importer: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn import(
        &self,
        reader: &mut dyn Read,
        ctx: &ImportContext,
    ) -> Result<ImportResult, Box<dyn std::error::Error + Send + Sync>>;
}

pub trait Exporter: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn export(
        &self,
        writer: &mut dyn Write,
        ctx: &ExportContext,
    ) -> Result<ExportResult, Box<dyn std::error::Error + Send + Sync>>;
}

pub struct PluginRegistry {
    importers: HashMap<String, Box<dyn Importer>>,
    exporters: HashMap<String, Box<dyn Exporter>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        let mut reg = Self {
            importers: HashMap::new(),
            exporters: HashMap::new(),
        };
        reg.register_importer(Box::new(json::JsonImporter));
        reg.register_exporter(Box::new(json::JsonExporter));
        reg.register_importer(Box::new(todoist::TodoistImporter));
        reg.register_exporter(Box::new(todoist::TodoistExporter));
        reg
    }

    pub fn register_importer(&mut self, importer: Box<dyn Importer>) {
        self.importers.insert(importer.name().to_lowercase(), importer);
    }

    pub fn register_exporter(&mut self, exporter: Box<dyn Exporter>) {
        self.exporters.insert(exporter.name().to_lowercase(), exporter);
    }

    pub fn get_importer(&self, name: &str) -> Option<&dyn Importer> {
        self.importers.get(&name.to_lowercase()).map(|b| b.as_ref())
    }

    pub fn get_exporter(&self, name: &str) -> Option<&dyn Exporter> {
        self.exporters.get(&name.to_lowercase()).map(|b| b.as_ref())
    }

    pub fn available_importers(&self) -> Vec<(&'static str, &'static str)> {
        let mut list: Vec<_> = self.importers.values().map(|i| (i.name(), i.description())).collect();
        list.sort_by_key(|(n, _)| *n);
        list
    }

    pub fn available_exporters(&self) -> Vec<(&'static str, &'static str)> {
        let mut list: Vec<_> = self.exporters.values().map(|e| (e.name(), e.description())).collect();
        list.sort_by_key(|(n, _)| *n);
        list
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "remote-import")]
pub async fn prepare_import_payload(format: &str, body: &[u8]) -> Result<Vec<u8>, String> {
    match format.to_lowercase().as_str() {
        "todoist" => todoist::prepare_todoist_import_payload(body).await,
        _ => Ok(body.to_vec()),
    }
}
