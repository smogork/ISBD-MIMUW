use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize};

pub type TableId = uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Schema {
    pub epoch: u64,
    pub tables: HashMap<TableId, TableMeta>,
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
