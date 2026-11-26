use std::{fs, path::PathBuf};

use proj3::{
    metastore::Metastore,
    schema::{ColumnMeta, LogicalType},
};

#[test]
fn destructor_deletes_backing_files() {
    let dir = std::env::temp_dir().join(format!("proj3-{}", uuid::Uuid::new_v4()));
    let metastore = Metastore::open(dir.clone()).unwrap();
    let column = ColumnMeta {
        name: "id".to_string(),
        typ: LogicalType::Int64,
    };
    let tid = metastore
        .create_table("t".to_string(), vec![column])
        .unwrap();

    let file = PathBuf::from(format!("{tid}/0.parkiet"));
    fs::create_dir_all(dir.join(tid.to_string())).unwrap();
    fs::write(dir.join(&file), b"data").unwrap();
    metastore.add_files(tid, vec![file.clone()]).unwrap();

    let snapshot = metastore.snapshot();
    metastore.drop_table(tid).unwrap();
    assert!(dir.join(&file).exists());

    drop(snapshot);
    assert!(!dir.join(&file).exists());

    fs::remove_dir_all(dir).unwrap();
}
