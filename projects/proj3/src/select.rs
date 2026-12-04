use std::{fs, path::Path};

use anyhow::{Context, Result};
use proj2::{Batch, ColumnBuffer, DataType, FileReader};

use crate::metastore::Metastore;

pub fn select(
    metastore: &Metastore,
    data_dir: &Path,
    table_name: &str,
    columns: Option<&[String]>,
    limit: Option<usize>,
) -> Result<Vec<Batch>> {
    let schema = metastore.snapshot();
    let table = schema
        .find_table(table_name)
        .with_context(|| format!("table {table_name} not found"))?;

    let mut indices: Vec<usize> = Vec::new();
    match columns {
        Some(names) => {
            for name in names {
                let index = table
                    .find_column(name)
                    .with_context(|| format!("column {name} not found in table {table_name}"))?;
                indices.push(index);
            }
        }
        None => {
            for i in 0..table.columns.len() {
                indices.push(i);
            }
        }
    }

    let mut batches: Vec<Batch> = Vec::new();
    let mut remaining = limit.unwrap_or(usize::MAX);

    for file in &table.backing_files {
        if remaining == 0 {
            break;
        }
        let handle = fs::File::open(data_dir.join(&file.path))
            .with_context(|| format!("cannot open data file {}", file.path.display()))?;
        // SAFETY: we are sole reader of the file
        let bytes = unsafe { memmap2::Mmap::map(&handle) }
            .with_context(|| format!("cannot map data file {}", file.path.display()))?;
        let reader = FileReader::new(&bytes)
            .with_context(|| format!("cannot parse data file {}", file.path.display()))?;

        for group in 0..reader.footer.group_rows.len() {
            if remaining == 0 {
                break;
            }
            let mut batch = Batch {
                rows: reader.footer.group_rows[group] as usize,
                columns: Vec::new(),
            };
            for &index in &indices {
                let mut buffer = ColumnBuffer::new(DataType::from(table.columns[index].typ));
                reader
                    .read_column(group, index, &mut buffer)
                    .with_context(|| format!("cannot read data file {}", file.path.display()))?;
                batch.columns.push(buffer);
            }
            if batch.rows > remaining {
                truncate(&mut batch, remaining);
            }
            remaining -= batch.rows;
            batches.push(batch);
        }
    }

    Ok(batches)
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
