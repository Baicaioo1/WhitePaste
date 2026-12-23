use crate::models::{
    AppSettings, ClipCounts, ClipItem, ClipKind, ClipListQuery, ClipListResponse, Collection,
    NewClip,
};
use crate::storage::blobs::{gc_orphan_blobs, total_blob_bytes};
use crate::storage::paths::{atomic_write, set_private_dir_perms, set_private_file_perms};
use chrono::Utc;
use rusqlite::{params, params_from_iter, types::Value, Connection, OptionalExtension};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Database {
    conn: Connection,
    db_path: PathBuf,
    blobs_dir: PathBuf,
    fts_trigram: bool,
}

impl Database {
    pub fn open(db_path: &Path, blobs_dir: &Path) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            set_private_dir_perms(parent);
        }
        fs::create_dir_all(blobs_dir).map_err(|e| e.to_string())?;
        set_private_dir_perms(blobs_dir);

        let conn = Connection::open(db_path).map_err(|e| format!("open sqlite failed: {e}"))?;
        set_private_file_perms(db_path);
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| e.to_string())?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(|e| e.to_string())?;
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| e.to_string())?;
        conn.pragma_update(None, "temp_store", "MEMORY")
            .map_err(|e| e.to_string())?;
        conn.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(|e| e.to_string())?;

        let check: String = conn
            .query_row("PRAGMA quick_check;", [], |r| r.get(0))
            .unwrap_or_else(|_| "error".to_string());
        if check != "ok" {
            log::warn!("SQLite quick_check reported: {check}");
        }

        let mut db = Self {
            conn,
            db_path: db_path.to_path_buf(),
            blobs_dir: blobs_dir.to_path_buf(),
            fts_trigram: false,
        };
        db.migrate()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory(blobs_dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(blobs_dir).map_err(|e| e.to_string())?;
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| e.to_string())?;
        let mut db = Self {
            conn,
            db_path: PathBuf::from(":memory:"),
            blobs_dir: blobs_dir.to_path_buf(),
            fts_trigram: false,
        };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&mut self) -> Result<(), String> {
        self.conn
            .execute_batch(
                r#"
                CREATE TABLE IF NOT EXISTS meta (
                    key   TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS clips (
                    id               INTEGER PRIMARY KEY AUTOINCREMENT,
                    kind             TEXT NOT NULL,
                    content_hash     TEXT NOT NULL UNIQUE,
                    text_content     TEXT,
                    html_content     TEXT,
                    rtf_content      TEXT,
                    blob_path        TEXT,
                    thumb_path       TEXT,
                    image_width      INTEGER,
                    image_height     INTEGER,
                    file_paths_json  TEXT NOT NULL DEFAULT '[]',
                    file_total_bytes INTEGER NOT NULL DEFAULT 0,
                    color_hex        TEXT,
                    color_rgb        TEXT,
                    source_app       TEXT,
                    source_bundle_id TEXT,
                    is_pinned        INTEGER NOT NULL DEFAULT 0,
                    copy_count       INTEGER NOT NULL DEFAULT 1,
                    char_count       INTEGER NOT NULL DEFAULT 0,
                    created_at       INTEGER NOT NULL,
                    updated_at       INTEGER NOT NULL,
                    byte_size        INTEGER NOT NULL DEFAULT 0
                );

                CREATE INDEX IF NOT EXISTS idx_clips_updated ON clips(is_pinned DESC, updated_at DESC);
                CREATE INDEX IF NOT EXISTS idx_clips_kind ON clips(kind, updated_at DESC);

                CREATE TABLE IF NOT EXISTS collections (
                    id         INTEGER PRIMARY KEY AUTOINCREMENT,
                    name       TEXT NOT NULL,
                    color      TEXT NOT NULL DEFAULT '#0A84FF',
                    icon       TEXT NOT NULL DEFAULT 'folder',
                    sort_order INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS clip_collections (
                    clip_id       INTEGER NOT NULL,
                    collection_id INTEGER NOT NULL,
                    PRIMARY KEY (clip_id, collection_id),
                    FOREIGN KEY (clip_id) REFERENCES clips(id) ON DELETE CASCADE,
                    FOREIGN KEY (collection_id) REFERENCES collections(id) ON DELETE CASCADE
                );
                "#,
            )
            .map_err(|e| format!("schema migrate failed: {e}"))?;

        let trigram_sql = r#"
            CREATE VIRTUAL TABLE IF NOT EXISTS clips_fts USING fts5(
                text_content,
                source_app,
                file_paths_json,
                content='clips',
                content_rowid='id',
                tokenize='trigram'
            );
        "#;

        if self.conn.execute_batch(trigram_sql).is_ok() {
            self.fts_trigram = true;
        } else {
            let unicode_sql = r#"
                CREATE VIRTUAL TABLE IF NOT EXISTS clips_fts USING fts5(
                    text_content,
                    source_app,
                    file_paths_json,
                    content='clips',
                    content_rowid='id',
                    tokenize='unicode61'
                );
            "#;
            self.conn
                .execute_batch(unicode_sql)
                .map_err(|e| format!("fts5 migrate failed: {e}"))?;
            self.fts_trigram = false;
        }

        self.conn
            .execute_batch(
                r#"
                CREATE TRIGGER IF NOT EXISTS clips_ai AFTER INSERT ON clips BEGIN
                    INSERT INTO clips_fts(rowid, text_content, source_app, file_paths_json)
                    VALUES (new.id, COALESCE(new.text_content, ''), COALESCE(new.source_app, ''), new.file_paths_json);
                END;

                CREATE TRIGGER IF NOT EXISTS clips_ad AFTER DELETE ON clips BEGIN
                    INSERT INTO clips_fts(clips_fts, rowid, text_content, source_app, file_paths_json)
                    VALUES ('delete', old.id, COALESCE(old.text_content, ''), COALESCE(old.source_app, ''), old.file_paths_json);
                END;

                CREATE TRIGGER IF NOT EXISTS clips_au AFTER UPDATE OF text_content, source_app, file_paths_json ON clips BEGIN
                    INSERT INTO clips_fts(clips_fts, rowid, text_content, source_app, file_paths_json)
                    VALUES ('delete', old.id, COALESCE(old.text_content, ''), COALESCE(old.source_app, ''), old.file_paths_json);
                    INSERT INTO clips_fts(rowid, text_content, source_app, file_paths_json)
                    VALUES (new.id, COALESCE(new.text_content, ''), COALESCE(new.source_app, ''), new.file_paths_json);
                END;
                "#,
            )
            .map_err(|e| format!("fts triggers failed: {e}"))?;

        self.set_meta("schema_version", "1")?;
        Ok(())
    }

    pub fn get_meta(&self, key: &str) -> Result<Option<String>, String> {
        self.conn
            .query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| e.to_string())
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO meta(key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn upsert_clip(&self, item: &NewClip) -> Result<ClipItem, String> {
        let now = Utc::now().timestamp_millis();
        let files_json =
            serde_json::to_string(&item.file_paths).unwrap_or_else(|_| "[]".to_string());
        let char_count = item
            .text_content
            .as_deref()
            .map(|s| s.chars().count() as i64)
            .unwrap_or(0);

        let existing_id: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM clips WHERE content_hash = ?1",
                params![item.content_hash],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        let clip_id = if let Some(id) = existing_id {
            self.conn
                .execute(
                    "UPDATE clips SET
                        updated_at = ?1,
                        copy_count = copy_count + 1,
                        source_app = COALESCE(?2, source_app),
                        source_bundle_id = COALESCE(?3, source_bundle_id)
                     WHERE id = ?4",
                    params![now, item.source_app, item.source_bundle_id, id],
                )
                .map_err(|e| e.to_string())?;
            id
        } else {
            self.conn
                .execute(
                    "INSERT INTO clips(
                        kind, content_hash, text_content, html_content, rtf_content,
                        blob_path, thumb_path, image_width, image_height,
                        file_paths_json, file_total_bytes, color_hex, color_rgb,
                        source_app, source_bundle_id, is_pinned, copy_count,
                        char_count, created_at, updated_at, byte_size
                    ) VALUES (
                        ?1, ?2, ?3, ?4, ?5,
                        ?6, ?7, ?8, ?9,
                        ?10, ?11, ?12, ?13,
                        ?14, ?15, 0, 1,
                        ?16, ?17, ?17, ?18
                    )",
                    params![
                        item.kind.as_str(),
                        item.content_hash,
                        item.text_content,
                        item.html_content,
                        item.rtf_content,
                        item.blob_path,
                        item.thumb_path,
                        item.image_width,
                        item.image_height,
                        files_json,
                        item.file_total_bytes,
                        item.color_hex,
                        item.color_rgb,
                        item.source_app,
                        item.source_bundle_id,
                        char_count,
                        now,
                        item.byte_size
                    ],
                )
                .map_err(|e| e.to_string())?;
            self.conn.last_insert_rowid()
        };

        self.get_clip(clip_id)?
            .ok_or_else(|| "inserted clip missing".to_string())
    }

    pub fn get_clip(&self, id: i64) -> Result<Option<ClipItem>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, content_hash, text_content, html_content, rtf_content,
                        blob_path, thumb_path, image_width, image_height,
                        file_paths_json, file_total_bytes, color_hex, color_rgb,
                        source_app, source_bundle_id, is_pinned, copy_count,
                        char_count, created_at, updated_at, byte_size
                 FROM clips WHERE id = ?1",
            )
            .map_err(|e| e.to_string())?;
        let item = stmt
            .query_row(params![id], |r| Self::row_to_clip(r))
            .optional()
            .map_err(|e| e.to_string())?;

        match item {
            Some(mut clip) => {
                clip.collection_ids = self.get_clip_collection_ids(clip.id)?;
                Ok(Some(clip))
            }
            None => Ok(None),
        }
    }

    pub fn list_clips(&self, query: &ClipListQuery) -> Result<ClipListResponse, String> {
        let mut conditions: Vec<String> = Vec::new();
        let mut values: Vec<Value> = Vec::new();

        if let Some(kind) = query.kind {
            conditions.push("c.kind = ?".to_string());
            values.push(Value::Text(kind.as_str().to_string()));
        }
        if query.pinned_only == Some(true) {
            conditions.push("c.is_pinned = 1".to_string());
        }
        if let Some(col_id) = query.collection_id {
            conditions.push(
                "EXISTS (SELECT 1 FROM clip_collections cc WHERE cc.clip_id = c.id AND cc.collection_id = ?)"
                    .to_string(),
            );
            values.push(Value::Integer(col_id));
        }
        if let Some(app) = query.source_app.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            conditions.push("c.source_app = ?".to_string());
            values.push(Value::Text(app.to_string()));
        }
        if let Some(raw_q) = query.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            // Trigram FTS5 requires >= 3 characters; shorter queries and fallback use LIKE so CJK 1-2 char searches always hit.
            let char_len = raw_q.chars().count();
            if self.fts_trigram && char_len >= 3 {
                let escaped = format!("\"{}\"", raw_q.replace('"', "\"\""));
                conditions.push(
                    "c.id IN (SELECT rowid FROM clips_fts WHERE clips_fts MATCH ?)".to_string(),
                );
                values.push(Value::Text(escaped));
            } else {
                let pattern = format!("%{}%", raw_q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
                conditions.push(
                    "(COALESCE(c.text_content, '') LIKE ? ESCAPE '\\' OR COALESCE(c.source_app, '') LIKE ? ESCAPE '\\' OR COALESCE(c.color_hex, '') LIKE ? ESCAPE '\\' OR c.file_paths_json LIKE ? ESCAPE '\\')"
                        .to_string(),
                );
                for _ in 0..4 {
                    values.push(Value::Text(pattern.clone()));
                }
            }
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        let count_sql = format!("SELECT COUNT(*) FROM clips c {where_clause}");
        let total: i64 = self
            .conn
            .query_row(&count_sql, params_from_iter(values.iter()), |r| r.get(0))
            .map_err(|e| e.to_string())?;

        let limit = query.limit.unwrap_or(200).clamp(1, 2000);
        let offset = query.offset.unwrap_or(0).max(0);
        let list_sql = format!(
            "SELECT c.id, c.kind, c.content_hash, c.text_content, c.html_content, c.rtf_content,
                    c.blob_path, c.thumb_path, c.image_width, c.image_height,
                    c.file_paths_json, c.file_total_bytes, c.color_hex, c.color_rgb,
                    c.source_app, c.source_bundle_id, c.is_pinned, c.copy_count,
                    c.char_count, c.created_at, c.updated_at, c.byte_size
             FROM clips c
             {where_clause}
             ORDER BY c.is_pinned DESC, c.updated_at DESC
             LIMIT ? OFFSET ?"
        );
        let mut list_vals = values;
        list_vals.push(Value::Integer(limit));
        list_vals.push(Value::Integer(offset));

        let mut stmt = self.conn.prepare(&list_sql).map_err(|e| e.to_string())?;
        let mut items: Vec<ClipItem> = stmt
            .query_map(params_from_iter(list_vals.iter()), Self::row_to_clip)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        for item in &mut items {
            item.collection_ids = self.get_clip_collection_ids(item.id)?;
        }

        let counts = self.get_counts()?;
        Ok(ClipListResponse {
            items,
            total,
            counts,
        })
    }

    pub fn get_counts(&self) -> Result<ClipCounts, String> {
        let mut counts = ClipCounts::default();
        let mut stmt = self
            .conn
            .prepare("SELECT kind, COUNT(*) FROM clips GROUP BY kind")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
            .map_err(|e| e.to_string())?;
        for row in rows.flatten() {
            counts.all += row.1;
            match row.0.as_str() {
                "text" => counts.text = row.1,
                "link" => counts.link = row.1,
                "image" => counts.image = row.1,
                "file" => counts.file = row.1,
                "color" => counts.color = row.1,
                "code" => counts.code = row.1,
                "rich_text" => counts.rich_text = row.1,
                _ => {}
            }
        }
        counts.pinned = self
            .conn
            .query_row("SELECT COUNT(*) FROM clips WHERE is_pinned = 1", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        Ok(counts)
    }

    pub fn toggle_pin(&self, id: i64) -> Result<bool, String> {
        let current: Option<i64> = self
            .conn
            .query_row(
                "SELECT is_pinned FROM clips WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let next = current.map(|v| if v == 0 { 1 } else { 0 }).unwrap_or(0);
        self.conn
            .execute(
                "UPDATE clips SET is_pinned = ?1 WHERE id = ?2",
                params![next, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(next == 1)
    }

    pub fn update_clip_text(&self, id: i64, new_text: &str, new_hash: &str) -> Result<ClipItem, String> {
        let now = Utc::now().timestamp_millis();
        let char_count = new_text.chars().count() as i64;
        let byte_size = new_text.len() as i64;
        if let Err(e) = self.conn.execute(
            "UPDATE clips SET text_content = ?1, content_hash = ?2, char_count = ?3, byte_size = ?4, updated_at = ?5 WHERE id = ?6",
            params![new_text, new_hash, char_count, byte_size, now, id],
        ) {
            if e.to_string().contains("UNIQUE constraint failed") {
                return Err("已存在相同内容的剪贴板条目".to_string());
            }
            return Err(e.to_string());
        }
        self.get_clip(id)?
            .ok_or_else(|| "clip not found".to_string())
    }

    pub fn delete_clips(&self, ids: &[i64]) -> Result<usize, String> {
        if ids.is_empty() {
            return Ok(0);
        }
        let mut deleted = 0;
        for id in ids {
            deleted += self
                .conn
                .execute("DELETE FROM clips WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
        }
        self.gc_blobs();
        Ok(deleted)
    }

    pub fn clear_history(&self, include_pinned_and_collections: bool) -> Result<usize, String> {
        let sql = if include_pinned_and_collections {
            "DELETE FROM clips"
        } else {
            "DELETE FROM clips WHERE is_pinned = 0 AND NOT EXISTS (SELECT 1 FROM clip_collections cc WHERE cc.clip_id = clips.id)"
        };
        let n = self.conn.execute(sql, []).map_err(|e| e.to_string())?;
        self.gc_blobs();
        Ok(n)
    }

    pub fn enforce_retention(&self, settings: &AppSettings) -> Result<usize, String> {
        let mut removed = 0usize;

        if settings.retention_days > 0 {
            let cutoff = Utc::now().timestamp_millis() - settings.retention_days * 86_400_000;
            removed += self
                .conn
                .execute(
                    "DELETE FROM clips
                     WHERE is_pinned = 0
                       AND updated_at < ?1
                       AND NOT EXISTS (SELECT 1 FROM clip_collections cc WHERE cc.clip_id = clips.id)",
                    params![cutoff],
                )
                .map_err(|e| e.to_string())?;
        }

        if settings.max_history_items > 0 {
            removed += self
                .conn
                .execute(
                    "DELETE FROM clips
                     WHERE id IN (
                         SELECT id FROM clips
                         WHERE is_pinned = 0
                           AND NOT EXISTS (SELECT 1 FROM clip_collections cc WHERE cc.clip_id = clips.id)
                         ORDER BY updated_at DESC
                         LIMIT -1 OFFSET ?1
                     )",
                    params![settings.max_history_items],
                )
                .map_err(|e| e.to_string())?;
        }

        if removed > 0 {
            self.gc_blobs();
        }
        Ok(removed)
    }

    pub fn gc_blobs(&self) -> usize {
        let mut referenced = HashSet::new();
        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT blob_path, thumb_path FROM clips WHERE blob_path IS NOT NULL OR thumb_path IS NOT NULL")
        {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?))
            }) {
                for row in rows.flatten() {
                    if let Some(b) = row.0 {
                        referenced.insert(b);
                    }
                    if let Some(t) = row.1 {
                        referenced.insert(t);
                    }
                }
            }
        }
        gc_orphan_blobs(&self.blobs_dir, &referenced)
    }

    pub fn list_collections(&self) -> Result<Vec<Collection>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT c.id, c.name, c.color, c.icon, c.sort_order, c.created_at,
                        (SELECT COUNT(*) FROM clip_collections cc WHERE cc.collection_id = c.id) AS item_count
                 FROM collections c
                 ORDER BY c.sort_order ASC, c.id ASC",
            )
            .map_err(|e| e.to_string())?;
        let res = stmt
            .query_map([], |r| {
                Ok(Collection {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    color: r.get(2)?,
                    icon: r.get(3)?,
                    sort_order: r.get(4)?,
                    created_at: r.get(5)?,
                    item_count: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string());
        res
    }

    pub fn create_collection(&self, name: &str, color: &str, icon: &str) -> Result<Collection, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("collection name cannot be empty".to_string());
        }
        let now = Utc::now().timestamp_millis();
        let next_order: i64 = self
            .conn
            .query_row("SELECT COALESCE(MAX(sort_order), 0) + 1 FROM collections", [], |r| r.get(0))
            .unwrap_or(1);
        self.conn
            .execute(
                "INSERT INTO collections(name, color, icon, sort_order, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![trimmed, color, icon, next_order, now],
            )
            .map_err(|e| e.to_string())?;
        let id = self.conn.last_insert_rowid();
        Ok(Collection {
            id,
            name: trimmed.to_string(),
            color: color.to_string(),
            icon: icon.to_string(),
            sort_order: next_order,
            item_count: 0,
            created_at: now,
        })
    }

    pub fn update_collection(&self, id: i64, name: &str, color: &str, icon: &str) -> Result<(), String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("collection name cannot be empty".to_string());
        }
        self.conn
            .execute(
                "UPDATE collections SET name = ?1, color = ?2, icon = ?3 WHERE id = ?4",
                params![trimmed, color, icon, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_collection(&self, id: i64) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM collections WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_clip_collections(&self, clip_id: i64, collection_ids: &[i64]) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM clip_collections WHERE clip_id = ?1", params![clip_id])
            .map_err(|e| e.to_string())?;
        for col_id in collection_ids {
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO clip_collections(clip_id, collection_id) VALUES (?1, ?2)",
                    params![clip_id, col_id],
                )
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn get_clip_collection_ids(&self, clip_id: i64) -> Result<Vec<i64>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT collection_id FROM clip_collections WHERE clip_id = ?1 ORDER BY collection_id ASC")
            .map_err(|e| e.to_string())?;
        let res = stmt
            .query_map(params![clip_id], |r| r.get(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string());
        res
    }

    pub fn storage_numbers(&self) -> (u64, u64, i64, i64, i64) {
        let db_bytes = fs::metadata(&self.db_path).map(|m| m.len()).unwrap_or(0);
        let blob_bytes = total_blob_bytes(&self.blobs_dir);
        let total_items = self
            .conn
            .query_row("SELECT COUNT(*) FROM clips", [], |r| r.get(0))
            .unwrap_or(0);
        let pinned_items = self
            .conn
            .query_row("SELECT COUNT(*) FROM clips WHERE is_pinned = 1", [], |r| r.get(0))
            .unwrap_or(0);
        let collection_items = self
            .conn
            .query_row("SELECT COUNT(DISTINCT clip_id) FROM clip_collections", [], |r| r.get(0))
            .unwrap_or(0);
        (db_bytes, blob_bytes, total_items, pinned_items, collection_items)
    }

    pub fn export_json(&self, path: &Path) -> Result<usize, String> {
        let resp = self.list_clips(&ClipListQuery {
            limit: Some(100_000),
            ..Default::default()
        })?;
        let collections = self.list_collections()?;
        let payload = serde_json::json!({
            "version": 1,
            "exportedAt": Utc::now().to_rfc3339(),
            "collections": collections,
            "clips": resp.items,
        });
        let bytes = serde_json::to_vec_pretty(&payload).map_err(|e| e.to_string())?;
        atomic_write(path, &bytes).map_err(|e| e.to_string())?;
        Ok(resp.items.len())
    }

    pub fn import_json(&self, path: &Path) -> Result<usize, String> {
        let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let parsed: serde_json::Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        let clips = parsed
            .get("clips")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "invalid backup format: missing clips array".to_string())?;

        // Build old_collection_id -> new_collection_id map, reusing existing collections by name.
        let mut col_map: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();
        if let Some(cols) = parsed.get("collections").and_then(|v| v.as_array()) {
            let existing = self.list_collections().unwrap_or_default();
            for c in cols {
                let Ok(col) = serde_json::from_value::<Collection>(c.clone()) else {
                    continue;
                };
                if let Some(found) = existing.iter().find(|e| e.name == col.name) {
                    col_map.insert(col.id, found.id);
                } else if let Ok(created) = self.create_collection(&col.name, &col.color, &col.icon) {
                    col_map.insert(col.id, created.id);
                }
            }
        }

        let mut imported = 0usize;
        for c in clips {
            let Ok(item) = serde_json::from_value::<ClipItem>(c.clone()) else {
                continue;
            };
            let new_clip = NewClip {
                kind: item.kind,
                content_hash: item.content_hash,
                text_content: item.text_content,
                html_content: item.html_content,
                rtf_content: item.rtf_content,
                blob_path: item.blob_path,
                thumb_path: item.thumb_path,
                image_width: item.image_width,
                image_height: item.image_height,
                file_paths: item.file_paths,
                file_total_bytes: item.file_total_bytes,
                color_hex: item.color_hex,
                color_rgb: item.color_rgb,
                source_app: item.source_app,
                source_bundle_id: item.source_bundle_id,
                byte_size: item.byte_size,
            };
            if let Ok(saved) = self.upsert_clip(&new_clip) {
                if item.is_pinned && !saved.is_pinned {
                    let _ = self.toggle_pin(saved.id);
                }
                if !item.collection_ids.is_empty() {
                    let mapped: Vec<i64> = item
                        .collection_ids
                        .iter()
                        .filter_map(|old_id| col_map.get(old_id).copied())
                        .collect();
                    if !mapped.is_empty() {
                        let mut merged = saved.collection_ids;
                        for cid in mapped {
                            if !merged.contains(&cid) {
                                merged.push(cid);
                            }
                        }
                        let _ = self.set_clip_collections(saved.id, &merged);
                    }
                }
                imported += 1;
            }
        }
        Ok(imported)
    }

    fn row_to_clip(r: &rusqlite::Row<'_>) -> rusqlite::Result<ClipItem> {
        let kind_str: String = r.get(1)?;
        let files_json: String = r.get(10)?;
        let file_paths: Vec<String> = serde_json::from_str(&files_json).unwrap_or_default();
        let is_pinned_int: i64 = r.get(16)?;
        Ok(ClipItem {
            id: r.get(0)?,
            kind: ClipKind::from_db(&kind_str),
            content_hash: r.get(2)?,
            text_content: r.get(3)?,
            html_content: r.get(4)?,
            rtf_content: r.get(5)?,
            blob_path: r.get(6)?,
            thumb_path: r.get(7)?,
            image_width: r.get(8)?,
            image_height: r.get(9)?,
            file_paths,
            file_total_bytes: r.get(11)?,
            color_hex: r.get(12)?,
            color_rgb: r.get(13)?,
            source_app: r.get(14)?,
            source_bundle_id: r.get(15)?,
            is_pinned: is_pinned_int != 0,
            copy_count: r.get(17)?,
            char_count: r.get(18)?,
            created_at: r.get(19)?,
            updated_at: r.get(20)?,
            byte_size: r.get(21)?,
            collection_ids: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_clip(hash: &str, text: &str, kind: ClipKind) -> NewClip {
        NewClip {
            kind,
            content_hash: hash.to_string(),
            text_content: Some(text.to_string()),
            html_content: None,
            rtf_content: None,
            blob_path: None,
            thumb_path: None,
            image_width: None,
            image_height: None,
            file_paths: vec![],
            file_total_bytes: 0,
            color_hex: None,
            color_rgb: None,
            source_app: Some("VS Code".to_string()),
            source_bundle_id: Some("com.microsoft.VSCode".to_string()),
            byte_size: text.len() as i64,
        }
    }

    #[test]
    fn dedup_bump_and_cjk_search() {
        let dir = std::env::temp_dir().join(format!("whitepaste-db-{}", uuid::Uuid::new_v4()));
        let db = Database::open_in_memory(&dir).unwrap();

        let a = db.upsert_clip(&sample_clip("h1", "你好世界 WhitePaste 剪贴板", ClipKind::Text)).unwrap();
        let b = db.upsert_clip(&sample_clip("h2", "const x = 42;", ClipKind::Code)).unwrap();
        let a2 = db.upsert_clip(&sample_clip("h1", "你好世界 WhitePaste 剪贴板", ClipKind::Text)).unwrap();

        assert_eq!(a.id, a2.id);
        assert_eq!(a2.copy_count, 2);
        assert_ne!(a.id, b.id);

        // Short CJK query (2 chars)
        let res_short = db.list_clips(&ClipListQuery {
            search: Some("剪贴".to_string()),
            ..Default::default()
        }).unwrap();
        assert_eq!(res_short.total, 1);
        assert_eq!(res_short.items[0].id, a.id);

        // Long query (FTS5 trigram or LIKE)
        let res_long = db.list_clips(&ClipListQuery {
            search: Some("WhitePaste".to_string()),
            ..Default::default()
        }).unwrap();
        assert_eq!(res_long.total, 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn retention_exempts_pinned_and_collections() {
        let dir = std::env::temp_dir().join(format!("whitepaste-ret-{}", uuid::Uuid::new_v4()));
        let db = Database::open_in_memory(&dir).unwrap();

        let pinned = db.upsert_clip(&sample_clip("p1", "pinned snippet", ClipKind::Text)).unwrap();
        db.toggle_pin(pinned.id).unwrap();

        let col = db.create_collection("Work", "#0A84FF", "briefcase").unwrap();
        let collected = db.upsert_clip(&sample_clip("c1", "collected snippet", ClipKind::Text)).unwrap();
        db.set_clip_collections(collected.id, &[col.id]).unwrap();

        db.upsert_clip(&sample_clip("n1", "normal 1", ClipKind::Text)).unwrap();
        db.upsert_clip(&sample_clip("n2", "normal 2", ClipKind::Text)).unwrap();

        let mut settings = AppSettings::default();
        settings.max_history_items = 1;
        settings.retention_days = 0;

        let pruned = db.enforce_retention(&settings).unwrap();
        assert_eq!(pruned, 1);

        let remaining = db.list_clips(&ClipListQuery::default()).unwrap();
        assert_eq!(remaining.total, 3);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_import_roundtrip_preserves_collections() {
        let dir = std::env::temp_dir().join(format!("whitepaste-bk-{}", uuid::Uuid::new_v4()));
        let backup_path = dir.join("backup.json");
        let db1 = Database::open_in_memory(&dir.join("b1")).unwrap();

        let col = db1.create_collection("Snippets", "#A855F7", "folder").unwrap();
        let clip = db1.upsert_clip(&sample_clip("k1", "important snippet", ClipKind::Text)).unwrap();
        db1.toggle_pin(clip.id).unwrap();
        db1.set_clip_collections(clip.id, &[col.id]).unwrap();
        assert_eq!(db1.export_json(&backup_path).unwrap(), 1);

        let db2 = Database::open_in_memory(&dir.join("b2")).unwrap();
        assert_eq!(db2.import_json(&backup_path).unwrap(), 1);
        let cols2 = db2.list_collections().unwrap();
        assert_eq!(cols2.len(), 1);
        assert_eq!(cols2[0].name, "Snippets");
        assert_eq!(cols2[0].item_count, 1);

        let list2 = db2.list_clips(&ClipListQuery::default()).unwrap();
        assert_eq!(list2.total, 1);
        assert!(list2.items[0].is_pinned);
        assert_eq!(list2.items[0].collection_ids, vec![cols2[0].id]);

        let _ = fs::remove_dir_all(&dir);
    }
}
