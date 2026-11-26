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
    pub fn find_table(&self, name: &str) -> &TableMeta {
        for table in self.tables.values() {
            if table.name == name {
                return table;
            }
        }
        panic!("table {name} not found");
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnMeta {
    pub name: String,
    pub typ: LogicalType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
