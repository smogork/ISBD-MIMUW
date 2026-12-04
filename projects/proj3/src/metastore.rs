use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
};

use anyhow::{Context, Result, bail};
use arc_swap::ArcSwap;

use crate::schema::{ColumnMeta, DataFile, Schema, TableId, TableMeta};

pub struct Metastore {
    dir: PathBuf,
    current: ArcSwap<Schema>,
    writer: Mutex<()>,
}

impl Metastore {
    pub fn open(dir: PathBuf) -> Result<Metastore> {
        fs::create_dir_all(&dir)
            .with_context(|| format!("cannot create directory {}", dir.display()))?;
        let schema = load(&dir)?;
        Ok(Metastore {
            dir,
            current: ArcSwap::from_pointee(schema),
            writer: Mutex::new(()),
        })
    }

    pub fn snapshot(&self) -> Arc<Schema> {
        self.current.load_full()
    }

    pub fn create_table(&self, name: String, columns: Vec<ColumnMeta>) -> Result<TableId> {
        let _guard = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = Schema::clone(&self.current.load());

        if name.is_empty() {
            bail!("table name is empty");
        }
        if next.find_table(&name).is_some() {
            bail!("table {name} already exists");
        }
        if columns.is_empty() {
            bail!("table {name} has no columns");
        }
        for (i, column) in columns.iter().enumerate() {
            if column.name.is_empty() {
                bail!("column name is empty");
            }
            for other in &columns[..i] {
                if other.name == column.name {
                    bail!("duplicate column {}", column.name);
                }
            }
        }

        let tid = TableId::new_v4();
        next.tables.insert(
            tid,
            TableMeta {
                tid,
                name,
                columns,
                backing_files: Vec::new(),
            },
        );

        self.save(next)?;
        Ok(tid)
    }

    pub fn drop_table(&self, tid: TableId) -> Result<()> {
        let _guard = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = Schema::clone(&self.current.load());

        let Some(removed) = next.tables.remove(&tid) else {
            bail!("table {tid} not found");
        };
        self.save(next)?;

        for file in &removed.backing_files {
            file.delete_on_drop(&self.dir);
        }
        Ok(())
    }

    pub fn add_files(&self, tid: TableId, files: Vec<PathBuf>) -> Result<()> {
        let _guard = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = Schema::clone(&self.current.load());

        let Some(table) = next.tables.get_mut(&tid) else {
            bail!("table {tid} no longer exists");
        };
        for path in files {
            table.backing_files.push(Arc::new(DataFile::new(path)));
        }

        self.save(next)
    }

    fn save(&self, mut next: Schema) -> Result<()> {
        next.epoch += 1;

        // fsync rename trick
        let tmp = self.dir.join("metastore.json.tmp");
        let file = File::create(&tmp).context("cannot create metastore temp file")?;
        let mut writer = BufWriter::new(&file);
        serde_json::to_writer(&mut writer, &next).context("cannot serialize metastore")?;
        writer.flush().context("cannot write metastore")?;
        file.sync_all().context("cannot sync metastore")?;
        fs::rename(&tmp, self.dir.join("metastore.json"))
            .context("cannot replace metastore file")?;
        File::open(&self.dir)
            .and_then(|dir| dir.sync_all())
            .context("cannot sync metastore directory")?;

        self.current.store(Arc::new(next));
        Ok(())
    }
}

fn load(dir: &Path) -> Result<Schema> {
    let path = dir.join("metastore.json");
    if !path.exists() {
        return Ok(Schema::default());
    }
    let file = File::open(&path).with_context(|| format!("cannot open {}", path.display()))?;
    let schema = serde_json::from_reader(BufReader::new(file))
        .with_context(|| format!("cannot parse {}", path.display()))?;
    Ok(schema)
}
