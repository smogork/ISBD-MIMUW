use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use proj2::{BATCH_SIZE, Column, ColumnBuffer, DataType, Field, FileWriter};

use crate::{metastore::Metastore, schema::TableMeta};

pub fn copy_csv(
    metastore: &Metastore,
    data_dir: &Path,
    csv_path: &Path,
    table_name: &str,
    has_header: bool,
    destination_columns: Option<Vec<String>>,
) -> Result<()> {
    let schema = metastore.snapshot();
    let table = schema
        .find_table(table_name)
        .with_context(|| format!("table {table_name} not found"))?;

    let mut targets: Vec<usize> = Vec::new();
    match destination_columns {
        Some(names) => {
            for name in &names {
                let index = table
                    .find_column(name)
                    .with_context(|| format!("column {name} not found in table {table_name}"))?;
                if targets.contains(&index) {
                    bail!("column {name} is listed twice");
                }
                targets.push(index);
            }
        }
        None => {
            for i in 0..table.columns.len() {
                targets.push(i);
            }
        }
    }
    if targets.len() != table.columns.len() {
        bail!(
            "destination columns must cover all {} columns of table {table_name}",
            table.columns.len()
        );
    }

    fs::create_dir_all(data_dir.join(table.tid.to_string()))
        .context("cannot create table directory")?;
    let file = PathBuf::from(format!("{}/{}.parkiet", table.tid, uuid::Uuid::new_v4()));
    let path = data_dir.join(&file);

    if let Err(e) = write_file(table, &targets, csv_path, has_header, &path) {
        let _ = fs::remove_file(&path);
        return Err(e);
    }
    if let Err(e) = metastore.add_files(table.tid, vec![file]) {
        let _ = fs::remove_file(&path);
        return Err(e);
    }
    Ok(())
}

fn write_file(
    table: &TableMeta,
    targets: &[usize],
    csv_path: &Path,
    has_header: bool,
    path: &Path,
) -> Result<()> {
    let mut fields: Vec<Field> = Vec::new();
    let mut buffers: Vec<ColumnBuffer> = Vec::new();
    for column in &table.columns {
        let data_type = DataType::from(column.typ);
        fields.push(Field::new(&column.name, data_type));
        buffers.push(ColumnBuffer::new(data_type));
    }
    reset(&mut buffers);

    let mut writer =
        FileWriter::create(path, proj2::Schema::new(fields)).context("cannot create data file")?;

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(has_header)
        .from_path(csv_path)
        .with_context(|| format!("cannot open {}", csv_path.display()))?;

    let mut rows = 0;
    for record in reader.records() {
        let record = record.context("cannot read csv")?;
        let line = record.position().map_or(0, |p| p.line());
        for i in 0..targets.len() {
            let Some(value) = record.get(i) else {
                bail!(
                    "line {line}: expected {} fields, found {}",
                    targets.len(),
                    record.len()
                );
            };
            match &mut buffers[targets[i]] {
                ColumnBuffer::Int64(values) => {
                    let number: i64 = value
                        .trim()
                        .parse()
                        .with_context(|| format!("line {line}: {value:?} is not a valid INT64"))?;
                    values.push(number);
                }
                ColumnBuffer::Varchar(strings) => {
                    strings.data.push_str(value);
                    strings.offsets.push(strings.data.len() as u32);
                }
                ColumnBuffer::Boolean(_) => {
                    bail!("BOOLEAN columns are not supported");
                }
            }
        }
        rows += 1;
        if rows == BATCH_SIZE {
            flush(&mut writer, &mut buffers)?;
            rows = 0;
        }
    }
    if rows > 0 {
        flush(&mut writer, &mut buffers)?;
    }

    let file = writer.finish().context("cannot finish data file")?;
    file.sync_all().context("cannot sync data file")?;
    Ok(())
}

fn flush(writer: &mut FileWriter<'_, File>, buffers: &mut [ColumnBuffer]) -> Result<()> {
    let mut columns: Vec<Column> = Vec::new();
    for buffer in buffers.iter() {
        columns.push(buffer.view());
    }
    writer
        .write_in_chunks(&columns)
        .context("cannot write data file")?;
    drop(columns);
    reset(buffers);
    Ok(())
}

fn reset(buffers: &mut [ColumnBuffer]) {
    for buffer in buffers.iter_mut() {
        match buffer {
            ColumnBuffer::Int64(values) => {
                values.clear();
            }
            ColumnBuffer::Varchar(strings) => {
                strings.data.clear();
                strings.offsets.clear();
                strings.offsets.push(0);
            }
            ColumnBuffer::Boolean(values) => {
                values.clear();
            }
        }
    }
}
