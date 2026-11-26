use std::{collections::HashMap, path::PathBuf};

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
    pub backing_files: Vec<PathBuf>,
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
