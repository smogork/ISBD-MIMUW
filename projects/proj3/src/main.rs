use std::path::Path;

use anyhow::Result;
use proj3::{
    copy::copy_csv,
    metastore::Metastore,
    schema::{ColumnMeta, LogicalType},
    select::select,
};

fn main() -> Result<()> {
    let dir = Path::new("metastore");
    let metastore = Metastore::open(dir.to_path_buf())?;

    if metastore.snapshot().find_table("users").is_none() {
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
        )?;
    }

    copy_csv(
        &metastore,
        dir,
        Path::new("data/users.csv"),
        "users",
        true,
        Some(vec!["id".to_string(), "name".to_string()]),
    )?;

    let columns = vec!["id".to_string(), "name".to_string()];
    let batches = select(&metastore, dir, "users", &columns, Some(99))?;
    for batch in &batches {
        for i in 0..batch.rows {
            let row = batch.row(i);
            println!("{} {}", row.int64(0), row.varchar(1));
        }
    }
    Ok(())
}
