//! Embedded vector store (D41): SQLite + sqlite-vec in a single file
//! (`index_cache/vectors.db`). Exact cosine search via the vec0 virtual
//! table; the schema is signed `"{model}|{prefix_version}|{dim}"` and
//! validated on open — a mismatch means "rebuild", never silent reuse.

use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::collections::HashSet;
use std::path::Path;
use std::sync::Once;

#[derive(Clone, Debug)]
pub struct VectorInfo {
    pub model: String,
    pub prefix_version: u32,
    pub dim: usize,
}

impl VectorInfo {
    pub fn signature(&self) -> String {
        format!("{}|{}|{}", self.model, self.prefix_version, self.dim)
    }
}

pub struct VectorStore {
    conn: Connection,
}

static EXT_INIT: Once = Once::new();

fn register_sqlite_vec() {
    EXT_INIT.call_once(|| {
        // SAFETY (reasoning): sqlite3_vec_init has the C signature
        // `int (*)(sqlite3*, char**, const sqlite3_api_routines*)`;
        // sqlite3_auto_extension expects the initializer pointer shape
        // used by rusqlite's own conversion (`sqlite3_auto_extension`
        // takes Option<unsafe extern fn(...)> transmute-able from the
        // entry point symbol). This is the exact pattern from
        // sqlite-vec's own Rust test suite.
        #[allow(clippy::missing_transmute_annotations)]
        unsafe {
            rusqlite::ffi::sqlite3_auto_extension(Some(std::mem::transmute(
                sqlite_vec::sqlite3_vec_init as *const (),
            )));
        }
    });
}

fn f32_blob(vec: &[f64]) -> Vec<u8> {
    vec.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect()
}

impl VectorStore {
    /// Open (creating if needed) the database at `path` and register the
    /// sqlite-vec extension process-wide.
    pub fn open(path: &Path) -> Result<VectorStore> {
        register_sqlite_vec();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("creating {}", parent.display()))?;
            }
        }
        let conn = Connection::open(path)
            .with_context(|| format!("opening vector store {}", path.display()))?;
        let version: String = conn
            .query_row("SELECT vec_version()", [], |r| r.get(0))
            .context("sqlite-vec extension not loaded")?;
        let _ = version;
        Ok(VectorStore { conn })
    }

    pub fn default_db_path() -> std::path::PathBuf {
        std::path::PathBuf::from("index_cache/vectors.db")
    }

    fn table_exists(&self, name: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type IN ('table','view') AND name = ?1",
            params![name],
            |r| r.get(0),
        )?;
        Ok(count > 0)
    }

    /// Stored signature info, if the store was initialized.
    pub fn info(&self) -> Result<Option<VectorInfo>> {
        if !self.table_exists("vec_meta")? {
            return Ok(None);
        }
        let mut stmt = self.conn.prepare("SELECT key, value FROM vec_meta")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut model = String::new();
        let mut prefix_version = 0u32;
        let mut dim = 0usize;
        for row in rows {
            let (key, value) = row?;
            match key.as_str() {
                "model" => model = value,
                "prefix_version" => prefix_version = value.parse().unwrap_or(0),
                "dim" => dim = value.parse().unwrap_or(0),
                _ => {}
            }
        }
        if dim == 0 {
            return Ok(None);
        }
        Ok(Some(VectorInfo {
            model,
            prefix_version,
            dim,
        }))
    }

    /// (Re)create the schema for `info`, dropping any existing vectors.
    pub fn reset(&self, info: &VectorInfo) -> Result<()> {
        self.conn
            .execute_batch("DROP TABLE IF EXISTS vec_chunks; DROP TABLE IF EXISTS vec_meta;")?;
        self.conn
            .execute_batch("CREATE TABLE vec_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);")?;
        let ddl = format!(
            "CREATE VIRTUAL TABLE vec_chunks USING vec0(chunk_id TEXT PRIMARY KEY, embedding float[{}] distance_metric=cosine)",
            info.dim
        );
        self.conn.execute_batch(&ddl)?;
        let mut stmt = self
            .conn
            .prepare("INSERT INTO vec_meta(key, value) VALUES (?1, ?2)")?;
        for (key, value) in [
            ("model", info.model.clone()),
            ("prefix_version", info.prefix_version.to_string()),
            ("dim", info.dim.to_string()),
        ] {
            stmt.execute(params![key, value])?;
        }
        Ok(())
    }

    pub fn upsert(&self, chunk_id: &str, vec: &[f64]) -> Result<()> {
        let blob = f32_blob(vec);
        self.conn.execute(
            "INSERT OR REPLACE INTO vec_chunks(chunk_id, embedding) VALUES (?1, vec_f32(?2))",
            params![chunk_id, blob],
        )?;
        Ok(())
    }

    pub fn ids(&self) -> Result<HashSet<String>> {
        let mut out = HashSet::new();
        if !self.table_exists("vec_chunks")? {
            return Ok(out);
        }
        let mut stmt = self.conn.prepare("SELECT chunk_id FROM vec_chunks")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        for row in rows {
            out.insert(row?);
        }
        Ok(out)
    }

    pub fn count(&self) -> Result<usize> {
        Ok(self.ids()?.len())
    }

    /// Delete vectors whose ids are not in `keep`. Returns removed count.
    pub fn prune_except(&self, keep: &HashSet<&str>) -> Result<usize> {
        if !self.table_exists("vec_chunks")? {
            return Ok(0);
        }
        let stale: Vec<String> = self
            .ids()?
            .into_iter()
            .filter(|id| !keep.contains(id.as_str()))
            .collect();
        let n = stale.len();
        for id in &stale {
            self.conn
                .execute("DELETE FROM vec_chunks WHERE chunk_id = ?1", params![id])?;
        }
        Ok(n)
    }

    /// Exact cosine search: returns `(chunk_id, cosine)` best-first.
    /// vec0 caps a single KNN query at 4096 rows, so the limit is clamped
    /// (ranks beyond that cannot affect recall@3/MRR-style consumers here).
    pub fn search(&self, query: &[f64], limit: usize) -> Result<Vec<(String, f64)>> {
        if !self.table_exists("vec_chunks")? {
            return Ok(Vec::new());
        }
        let limit = limit.min(4096);
        let blob = f32_blob(query);
        let mut stmt = self.conn.prepare(
            "SELECT chunk_id, distance FROM vec_chunks \
             WHERE embedding MATCH vec_f32(?1) ORDER BY distance LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![blob, limit as i64], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, distance) = row?;
            out.push((id, 1.0 - distance));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(tag: &str) -> (std::path::PathBuf, VectorStore) {
        let dir = std::env::temp_dir().join(format!("ragnamok-store-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("vectors.db");
        let _ = std::fs::remove_file(&path);
        let store = VectorStore::open(&path).expect("open store");
        (path, store)
    }

    #[test]
    fn vec0_roundtrip_search_and_prune() {
        let (path, store) = temp_store("roundtrip");
        assert!(
            store.info().expect("info").is_none(),
            "fresh store uninitialized"
        );
        let info = VectorInfo {
            model: "m".to_string(),
            prefix_version: 2,
            dim: 2,
        };
        store.reset(&info).expect("reset");
        assert_eq!(
            store.info().expect("info").expect("some").signature(),
            "m|2|2"
        );
        store.upsert("a", &[1.0, 0.0]).expect("upsert a");
        store.upsert("b", &[0.0, 1.0]).expect("upsert b");
        store.upsert("stale", &[9.0, 9.0]).expect("upsert stale");
        let hits = store.search(&[1.0, 0.1], 10).expect("search");
        assert_eq!(hits.first().map(|h| h.0.as_str()), Some("a"));
        assert!((hits[0].1 - 0.995).abs() < 0.01, "cosine ~{:.3}", hits[0].1);

        let keep: HashSet<&str> = ["a", "b"].into_iter().collect();
        assert_eq!(store.prune_except(&keep).expect("prune"), 1);
        assert_eq!(store.count().expect("count"), 2);
        std::fs::remove_dir_all(path.parent().expect("dir")).expect("cleanup");
    }

    #[test]
    fn reset_drops_previous_vectors() {
        let (path, store) = temp_store("reset");
        let info = VectorInfo {
            model: "m".to_string(),
            prefix_version: 2,
            dim: 2,
        };
        store.reset(&info).expect("reset1");
        store.upsert("a", &[1.0, 0.0]).expect("upsert");
        store.reset(&info).expect("reset2");
        assert_eq!(store.count().expect("count"), 0, "reset drops vectors");
        std::fs::remove_dir_all(path.parent().expect("dir")).expect("cleanup");
    }
}
