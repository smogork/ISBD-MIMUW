use std::{fs, path::Path};

use proj2::{Batch, ColumnBuffer, FileReader};

use crate::metastore::Metastore;

pub fn select_all(
    metastore: &Metastore,
    data_dir: &Path,
    table_name: &str,
    limit: Option<usize>,
) -> Vec<Batch> {
    let schema = metastore.snapshot();
    let table = schema.find_table(table_name);

    let mut batches: Vec<Batch> = Vec::new();
    let mut remaining = limit.unwrap_or(usize::MAX);

    for file in &table.backing_files {
        if remaining == 0 {
            break;
        }
        let bytes = fs::read(data_dir.join(file)).unwrap();
        let reader = FileReader::new(&bytes).unwrap();

        for group in 0..reader.footer.group_rows.len() {
            if remaining == 0 {
                break;
            }
            let mut batch = Batch::default();
            reader.read_batch(group, &mut batch).unwrap();
            if batch.rows > remaining {
                truncate(&mut batch, remaining);
            }
            remaining -= batch.rows;
            batches.push(batch);
        }
    }

    batches
}

fn truncate(batch: &mut Batch, rows: usize) {
    for column in batch.columns.iter_mut() {
        match column {
            ColumnBuffer::Int64(values) => {
                values.truncate(rows);
            }
            ColumnBuffer::Varchar(strings) => {
                strings.offsets.truncate(rows + 1);
                let end = strings.offsets[rows] as usize;
                strings.data.truncate(end);
            }
            ColumnBuffer::Boolean(values) => {
                values.truncate(rows);
            }
        }
    }
    batch.rows = rows;
}
