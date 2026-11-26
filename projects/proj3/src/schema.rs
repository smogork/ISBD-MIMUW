use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

use proj2::DataType;
use serde::{Deserialize, Serialize};

pub type TableId = uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Schema {
    pub epoch: u64,
    pub tables: HashMap<TableId, TableMeta>,
}

impl Schema {
    pub fn find_table(&self, name: &str) -> Option<&TableMeta> {
        self.tables.values().find(|table| table.name == name)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableMeta {
    pub tid: TableId,
    pub name: String,
    pub columns: Vec<ColumnMeta>,
    // relative to /data
    pub backing_files: Vec<Arc<DataFile>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DataFile {
    pub path: PathBuf,
    #[serde(skip)]
    delete_on_drop: OnceLock<PathBuf>,
}

impl DataFile {
    pub fn new(path: PathBuf) -> DataFile {
        DataFile {
            path,
            delete_on_drop: OnceLock::new(),
        }
    }

    pub fn delete_on_drop(&self, data_dir: &Path) {
        let _ = self.delete_on_drop.set(data_dir.join(&self.path));
    }
}

impl Drop for DataFile {
    fn drop(&mut self) {
        let Some(full) = self.delete_on_drop.get() else {
            return;
        };
        let _ = fs::remove_file(full);
        if let Some(dir) = full.parent() {
            let _ = fs::remove_dir(dir);
        }
    }
}

impl TableMeta {
    pub fn find_column(&self, name: &str) -> Option<usize> {
        for (i, column) in self.columns.iter().enumerate() {
            if column.name == name {
                return Some(i);
            }
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnMeta {
    pub name: String,
    pub typ: LogicalType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogicalType {
    Int64,
    Varchar,
}

impl From<LogicalType> for DataType {
    fn from(typ: LogicalType) -> DataType {
        match typ {
            LogicalType::Int64 => DataType::Int64,
            LogicalType::Varchar => DataType::Varchar,
        }
    }
}
