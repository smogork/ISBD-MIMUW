use std::path::PathBuf;

use proj3::{
    metastore::Metastore,
    schema::{ColumnMeta, LogicalType},
};

fn main() {
    let dir = "metastore".to_string();
    let metastore = Metastore::open(PathBuf::from(dir));

    let tid = metastore.create_table(
        "table".to_string(),
        vec![
            ColumnMeta {
                name: "id".to_string(),
                typ: LogicalType::Int64,
            },
            ColumnMeta {
                name: "name".to_string(),
                typ: LogicalType::Varchar,
            },
        ],
    );
    metastore.add_files(tid, vec![PathBuf::from("test/parkiet")]);

    let schema = metastore.snapshot();
    println!("epoch {}", schema.epoch);
    for table in schema.tables.values() {
        println!(
            "{} {} {:?} {:?}",
            table.tid, table.name, table.columns, table.backing_files
        );
    }
}
