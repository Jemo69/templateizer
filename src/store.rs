use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, params};

use crate::model::{Comment, ItemKind, SavedItem};

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn new_id() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}-{seq:x}")
}

/// App-private files directory supplied by the Android host before the Rust app starts.
static ANDROID_FILES_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn install_android_files_dir(path: PathBuf) {
    let _ = ANDROID_FILES_DIR.set(path);
}

/// Kotlin calls this with `Context.getFilesDir()` before `RuneView` starts the app spec.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_jemo_templateizer_TemplateizerActivity_installDataDir(
    env: *mut jni_sys::JNIEnv,
    _this: jni_sys::jobject,
    path: jni_sys::jstring,
) {
    unsafe {
        let table = &**env;
        let (Some(get), Some(release)) = (table.GetStringUTFChars, table.ReleaseStringUTFChars)
        else {
            return;
        };
        let mut copy: jni_sys::jboolean = 0;
        let chars = get(env, path, &mut copy);
        if chars.is_null() {
            return;
        }
        let text = std::ffi::CStr::from_ptr(chars)
            .to_string_lossy()
            .into_owned();
        release(env, path, chars);
        let dir = PathBuf::from(text);
        if dir.is_absolute() {
            install_android_files_dir(dir);
        }
    }
}

pub(crate) fn data_root() -> PathBuf {
    if let Some(files) = ANDROID_FILES_DIR.get() {
        return files.join("templateizer");
    }
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(dir).join("Templateizer");
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("templateizer")
}

#[derive(Clone, Debug)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new() -> io::Result<Self> {
        Self::at(data_root())
    }

    pub fn at(root: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(root.join("media"))?;
        let store = Self { root };
        for kind in [ItemKind::Design, ItemKind::Template] {
            if !store.file(kind).exists() {
                store.write_list(kind, &[])?;
            }
        }
        if !store.comments_file().exists() {
            store.write_comments(&[])?;
        }
        let _ = store.open_db();
        Ok(store)
    }

    fn file(&self, kind: ItemKind) -> PathBuf {
        self.root.join(kind.file_name())
    }

    fn comments_file(&self) -> PathBuf {
        self.root.join("comments.json")
    }

    fn read_comments(&self) -> Vec<Comment> {
        let Ok(json) = fs::read_to_string(self.comments_file()) else { return Vec::new() };
        serde_json::from_str(&json).unwrap_or_default()
    }

    fn write_comments(&self, comments: &[Comment]) -> io::Result<()> {
        let json = serde_json::to_string_pretty(comments)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let path = self.comments_file();
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, json)?;
        fs::rename(temp, path)
    }

    fn mirror_comments(&self, comments: &[Comment]) -> rusqlite::Result<()> {
        let mut db = self.open_db()?;
        let tx = db.transaction()?;
        tx.execute("DELETE FROM comments", [])?;
        for comment in comments {
            tx.execute(
                "INSERT INTO comments (id, author, body, target, resolved, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![comment.id, comment.author, comment.body, comment.target,
                    comment.resolved as i64, comment.created_at],
            )?;
        }
        tx.commit()
    }

    pub fn list_comments(&self) -> Vec<Comment> {
        let comments = self.read_comments();
        if !comments.is_empty() {
            return comments;
        }
        let Ok(db) = self.open_db() else { return Vec::new() };
        let Ok(mut statement) = db.prepare(
            "SELECT id, author, body, target, resolved, created_at FROM comments ORDER BY created_at, id",
        ) else { return Vec::new() };
        let Ok(rows) = statement.query_map([], |row| {
            Ok(Comment {
                id: row.get(0)?, author: row.get(1)?, body: row.get(2)?, target: row.get(3)?,
                resolved: row.get::<_, i64>(4)? != 0, created_at: row.get(5)?,
            })
        }) else { return Vec::new() };
        let recovered: Vec<Comment> = rows.filter_map(|row| row.ok()).collect();
        if !recovered.is_empty() {
            let _ = self.write_comments(&recovered);
        }
        recovered
    }

    pub fn save_comment(&self, comment: Comment) -> io::Result<()> {
        let mut comments = self.read_comments();
        if let Some(existing) = comments.iter_mut().find(|old| old.id == comment.id) {
            *existing = comment;
        } else {
            comments.push(comment);
        }
        self.write_comments(&comments)?;
        let _ = self.mirror_comments(&comments);
        Ok(())
    }

    pub fn delete_comment(&self, id: &str) -> io::Result<()> {
        let comments: Vec<Comment> = self.read_comments().into_iter().filter(|c| c.id != id).collect();
        self.write_comments(&comments)?;
        let _ = self.mirror_comments(&comments);
        Ok(())
    }

    pub fn sqlite_path(&self) -> PathBuf {
        self.root.join("templateizer.sqlite")
    }

    fn open_db(&self) -> rusqlite::Result<Connection> {
        let db = Connection::open(self.sqlite_path())?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS items (
                kind TEXT NOT NULL,
                id TEXT NOT NULL,
                name TEXT NOT NULL,
                design TEXT NOT NULL,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (kind, id)
            );
            CREATE TABLE IF NOT EXISTS comments (
                id TEXT PRIMARY KEY,
                author TEXT NOT NULL,
                body TEXT NOT NULL,
                target TEXT NOT NULL,
                resolved INTEGER NOT NULL,
                created_at INTEGER NOT NULL
            )",
        )?;
        Ok(db)
    }

    fn mirror_sqlite(&self, kind: ItemKind, items: &[SavedItem]) -> rusqlite::Result<()> {
        let mut db = self.open_db()?;
        let tx = db.transaction()?;
        tx.execute("DELETE FROM items WHERE kind = ?1", params![kind.db_name()])?;
        for item in items {
            let design = serde_json::to_string(&item.design)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
            tx.execute(
                "INSERT INTO items (kind, id, name, design, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![kind.db_name(), item.id, item.name, design, now],
            )?;
        }
        tx.commit()
    }

    pub fn sqlite_items(&self, kind: ItemKind) -> Vec<SavedItem> {
        let Ok(db) = self.open_db() else { return Vec::new() };
        let Ok(mut statement) = db.prepare(
            "SELECT id, name, design FROM items WHERE kind = ?1 ORDER BY updated_at, id",
        ) else { return Vec::new() };
        let Ok(rows) = statement.query_map(params![kind.db_name()], |row| {
            let id: String = row.get(0)?;
            let name: String = row.get(1)?;
            let design: String = row.get(2)?;
            Ok((id, name, design))
        }) else { return Vec::new() };
        rows.filter_map(|row| row.ok()).filter_map(|(id, name, design)| {
            serde_json::from_str(&design).ok().map(|design| SavedItem { id, name, design })
        }).collect()
    }

    pub fn media_dir(&self) -> PathBuf {
        self.root.join("media")
    }

    pub fn media_path(&self, name: &str) -> PathBuf {
        self.media_dir().join(name)
    }

    fn read_list(&self, kind: ItemKind) -> Vec<SavedItem> {
        let Ok(json) = fs::read_to_string(self.file(kind)) else { return Vec::new() };
        serde_json::from_str(&json).unwrap_or_default()
    }

    fn write_list(&self, kind: ItemKind, items: &[SavedItem]) -> io::Result<()> {
        let json = serde_json::to_string_pretty(items)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let path = self.file(kind);
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, json)?;
        fs::rename(temp, path)
    }

    pub fn list(&self, kind: ItemKind) -> Vec<SavedItem> {
        let items = self.read_list(kind);
        if !items.is_empty() {
            return items;
        }
        let recovered = self.sqlite_items(kind);
        if !recovered.is_empty() {
            let _ = self.write_list(kind, &recovered);
        }
        recovered
    }

    pub fn save(&self, kind: ItemKind, item: SavedItem) -> io::Result<()> {
        let mut items = self.read_list(kind);
        if let Some(existing) = items.iter_mut().find(|old| old.id == item.id) {
            *existing = item;
        } else {
            items.push(item);
        }
        self.write_list(kind, &items)?;
        let _ = self.mirror_sqlite(kind, &items);
        Ok(())
    }

    pub fn delete(&self, kind: ItemKind, id: &str) -> io::Result<()> {
        let items: Vec<SavedItem> = self.read_list(kind).into_iter().filter(|item| item.id != id).collect();
        self.write_list(kind, &items)?;
        let _ = self.mirror_sqlite(kind, &items);
        Ok(())
    }

    pub fn load(&self, kind: ItemKind, id: &str) -> Option<SavedItem> {
        self.read_list(kind).into_iter().find(|item| item.id == id)
    }

    pub fn import_media(&self, source: &Path) -> io::Result<String> {
        let extension = source.extension().and_then(|ext| ext.to_str()).unwrap_or("png");
        let name = format!("{}.{}", new_id(), extension);
        fs::copy(source, self.media_path(&name))?;
        Ok(name)
    }

    #[allow(dead_code)]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Canvas, Design};

    fn item(id: &str) -> SavedItem {
        SavedItem {
            id: id.to_owned(),
            name: format!("Item {id}"),
            design: Design::new("test", Canvas::new(100, 100, "#ffffff"), vec![]),
        }
    }

    #[test]
    fn android_files_dir_is_used_before_env_fallback() {
        let files = std::env::temp_dir().join(format!("templateizer-android-files-{}", new_id()));
        install_android_files_dir(files.clone());
        assert_eq!(data_root(), files.join("templateizer"));
    }

    #[test]
    fn save_load_and_delete_round_trip() {
        let root = std::env::temp_dir().join(format!("templateizer-test-{}", new_id()));
        let store = Store::at(root.clone()).unwrap();
        store.save(ItemKind::Design, item("a")).unwrap();
        store.save(ItemKind::Design, item("b")).unwrap();
        assert_eq!(store.list(ItemKind::Design).len(), 2);
        assert_eq!(store.sqlite_items(ItemKind::Design).len(), 2);
        assert!(store.sqlite_path().exists());
        assert_eq!(store.load(ItemKind::Design, "a").unwrap().name, "Item a");
        store.save(ItemKind::Design, SavedItem { name: "Renamed".into(), ..item("a") }).unwrap();
        assert_eq!(store.list(ItemKind::Design).len(), 2);
        assert_eq!(store.load(ItemKind::Design, "a").unwrap().name, "Renamed");
        store.delete(ItemKind::Design, "b").unwrap();
        assert_eq!(store.list(ItemKind::Design).len(), 1);
        assert_eq!(store.sqlite_items(ItemKind::Design).len(), 1);
        assert!(store.load(ItemKind::Design, "b").is_none());

        let comment = Comment::new("agent", "Change the headline", "design-a");
        store.save_comment(comment.clone()).unwrap();
        assert_eq!(store.list_comments().len(), 1);
        let id = comment.id.clone();
        let resolved = Comment { resolved: true, ..comment };
        store.save_comment(resolved).unwrap();
        assert!(store.list_comments()[0].resolved);
        store.delete_comment(&id).unwrap();
        assert!(store.list_comments().is_empty());
        fs::remove_dir_all(root).unwrap();
    }
}
