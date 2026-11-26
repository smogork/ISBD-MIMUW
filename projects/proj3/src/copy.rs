use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

use proj2::{BATCH_SIZE, Column, ColumnBuffer, DataType, Field, FileWriter};

use crate::{
    metastore::Metastore,
    schema::{Schema, TableMeta},
};

pub fn copy_csv(
    metastore: &Metastore,
    data_dir: &Path,
    csv_path: &Path,
    table_name: &str,
    has_header: bool,
    destination_columns: Option<Vec<String>>,
) {
    let schema = metastore.snapshot();
    let table = find_table(&schema, table_name);

    let mut targets: Vec<usize> = Vec::new();
    match destination_columns {
        Some(names) => {
            for name in &names {
                targets.push(find_column(table, name));
            }
        }
        None => {
            for i in 0..table.columns.len() {
                targets.push(i);
            }
        }
    }

    let mut fields: Vec<Field> = Vec::new();
    let mut buffers: Vec<ColumnBuffer> = Vec::new();
    for column in &table.columns {
        let data_type = DataType::from(column.typ);
        fields.push(Field::new(&column.name, data_type));
        buffers.push(ColumnBuffer::new(data_type));
    }
    reset(&mut buffers);

    fs::create_dir_all(data_dir.join(table.tid.to_string())).unwrap();
    let file = PathBuf::from(format!("{}/{}.parkiet", table.tid, uuid::Uuid::new_v4()));
    let mut writer = FileWriter::create(data_dir.join(&file), proj2::Schema::new(fields)).unwrap();

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(has_header)
        .from_path(csv_path)
        .unwrap();

    let mut rows = 0;
    for record in reader.records() {
        let record = record.unwrap();
        for i in 0..targets.len() {
            let value = &record[i];
            match &mut buffers[targets[i]] {
                ColumnBuffer::Int64(values) => {
                    values.push(value.parse().unwrap());
                }
                ColumnBuffer::Varchar(strings) => {
                    strings.data.push_str(value);
                    strings.offsets.push(strings.data.len() as u32);
                }
                ColumnBuffer::Boolean(_) => unreachable!(),
            }
        }
        rows += 1;
        if rows == BATCH_SIZE {
            flush(&mut writer, &mut buffers);
            rows = 0;
        }
    }
    if rows > 0 {
        flush(&mut writer, &mut buffers);
    }

    let file_handle = writer.finish().unwrap();
    file_handle.sync_all().unwrap();

    metastore.add_files(table.tid, vec![file]);
}

fn find_table<'a>(schema: &'a Schema, name: &str) -> &'a TableMeta {
    for table in schema.tables.values() {
        if table.name == name {
            return table;
        }
    }
    panic!("table {name} not found");
}

fn find_column(table: &TableMeta, name: &str) -> usize {
    for (i, col_meta) in table.columns.iter().enumerate() {
        if col_meta.name == name {
            return i;
        }
    }
    panic!("column {name} not found");
}

fn flush(writer: &mut FileWriter<'_, File>, buffers: &mut [ColumnBuffer]) {
    let mut columns: Vec<Column> = Vec::new();
    for buffer in buffers.iter() {
        columns.push(buffer.view());
    }
    writer.write_in_chunks(&columns).unwrap();
    drop(columns);
    reset(buffers);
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
