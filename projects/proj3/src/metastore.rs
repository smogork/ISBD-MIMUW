use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use arc_swap::ArcSwap;

use crate::schema::{ColumnMeta, Schema, TableId, TableMeta};

pub struct Metastore {
    dir: PathBuf,
    current: ArcSwap<Schema>,
    writer: Mutex<()>,
}

impl Metastore {
    pub fn open(dir: PathBuf) -> Metastore {
        fs::create_dir_all(&dir).unwrap();
        let schema = load(&dir);
        Metastore {
            dir,
            current: ArcSwap::from_pointee(schema),
            writer: Mutex::new(()),
        }
    }

    pub fn snapshot(&self) -> Arc<Schema> {
        self.current.load_full()
    }

    pub fn create_table(&self, name: String, columns: Vec<ColumnMeta>) -> TableId {
        let _guard = self.writer.lock().unwrap();
        let mut next = Schema::clone(&self.current.load());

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

        self.save(next);
        tid
    }

    pub fn drop_table(&self, tid: TableId) {
        let _guard = self.writer.lock().unwrap();
        let mut next = Schema::clone(&self.current.load());

        next.tables.remove(&tid);

        self.save(next);
    }

    pub fn add_files(&self, tid: TableId, files: Vec<PathBuf>) {
        let _guard = self.writer.lock().unwrap();
        let mut next = Schema::clone(&self.current.load());

        let table = next.tables.get_mut(&tid).unwrap();
        table.backing_files.extend(files);

        self.save(next);
    }

    fn save(&self, mut next: Schema) {
        next.epoch += 1;

        // fsync rename trick
        let tmp = self.dir.join("metastore.json.tmp");
        let file = File::create(&tmp).unwrap();
        let mut writer = BufWriter::new(&file);
        serde_json::to_writer(&mut writer, &next).unwrap();
        writer.flush().unwrap();
        file.sync_all().unwrap();
        fs::rename(&tmp, self.dir.join("metastore.json")).unwrap();
        File::open(&self.dir).unwrap().sync_all().unwrap();

        self.current.store(Arc::new(next));
    }
}

fn load(dir: &Path) -> Schema {
    let path = dir.join("metastore.json");
    if !path.exists() {
        return Schema::default();
    }
    let file = File::open(path).unwrap();
    serde_json::from_reader(BufReader::new(file)).unwrap()
}
