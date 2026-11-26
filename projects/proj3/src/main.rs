use std::path::Path;

use proj3::{
    copy::copy_csv,
    metastore::Metastore,
    schema::{ColumnMeta, LogicalType},
    select::select_all,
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

    let batches = select_all(&metastore, dir, "users", Some(99));
    for batch in &batches {
        for i in 0..batch.rows {
            let row = batch.row(i);
            println!("{} {}", row.int64(0), row.varchar(1));
        }
    }
}
