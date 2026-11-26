use std::{fs, path::Path};

use proj2::{Batch, FileReader};
use proj3::{
    copy::copy_csv,
    metastore::Metastore,
    schema::{ColumnMeta, LogicalType},
};

fn main() {
    let dir = Path::new("metastore");
    let metastore = Metastore::open(dir.to_path_buf());

    if !metastore
        .snapshot()
        .tables
        .values()
        .any(|t| t.name == "users")
    {
        metastore.create_table(
            "users".to_string(),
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
    }

    copy_csv(
        &metastore,
        dir,
        Path::new("data/users.csv"),
        "users",
        true,
        Some(vec!["id".to_string(), "name".to_string()]),
    );

    let schema = metastore.snapshot();
    let mut batch = Batch::default();
    for table in schema.tables.values() {
        println!("{} ({} files)", table.name, table.backing_files.len());
        for file in &table.backing_files {
            let bytes = fs::read(dir.join(file)).unwrap();
            let reader = FileReader::new(&bytes).unwrap();
            for group in 0..reader.footer.group_rows.len() {
                reader.read_batch(group, &mut batch).unwrap();
                for i in 0..batch.rows {
                    let row = batch.row(i);
                    println!("{} {}", row.int64(0), row.varchar(1));
                }
            }
        }
    }
}
