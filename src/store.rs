// SQLite metadata store for Telegram messages/files.
// Used by virtual FS filters and channel scanning.

use anyhow::Result;
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct FileMeta {
    pub account: String,
    pub channel: String,
    pub file_id: i32,
    pub name: String,
    pub size: u64,
    pub mime: Option<String>,
    pub date: String, // YYYY-MM-DD
    pub msg_id: i64,
}

pub struct MetadataStore {
    conn: Mutex<Connection>,
}

impl MetadataStore {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS files (
                id INTEGER PRIMARY KEY,
                account TEXT NOT NULL,
                channel TEXT NOT NULL,
                file_id INTEGER NOT NULL,
                name TEXT NOT NULL,
                size INTEGER NOT NULL,
                mime TEXT,
                date TEXT NOT NULL,
                msg_id INTEGER NOT NULL,
                UNIQUE(account, channel, msg_id)
            );
            CREATE INDEX IF NOT EXISTS idx_account_channel ON files(account, channel);
            CREATE INDEX IF NOT EXISTS idx_date ON files(date);
            CREATE INDEX IF NOT EXISTS idx_size ON files(size);
            ",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn upsert(&self, meta: &FileMeta) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO files (account, channel, file_id, name, size, mime, date, msg_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                meta.account,
                meta.channel,
                meta.file_id,
                meta.name,
                meta.size as i64,
                meta.mime,
                meta.date,
                meta.msg_id
            ],
        )?;
        Ok(())
    }

    pub fn query(
        &self,
        account: &str,
        channel: Option<&str>,
        file_type: Option<&str>,
        min_size: Option<u64>,
        max_size: Option<u64>,
        date_prefix: Option<&str>,
    ) -> Result<Vec<FileMeta>> {
        let conn = self.conn.lock().unwrap();
        let mut sql = String::from("SELECT account, channel, file_id, name, size, mime, date, msg_id FROM files WHERE account = ?1");
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(account.to_string())];
        let mut idx = 2;

        if let Some(ch) = channel {
            sql.push_str(&format!(" AND channel = ?{}", idx));
            params.push(Box::new(ch.to_string()));
            idx += 1;
        }
        if let Some(t) = file_type {
            // simple mime/extension match
            sql.push_str(&format!(" AND (mime LIKE ?{} OR name LIKE ?{})", idx, idx + 1));
            let like = format!("%{}%", t);
            params.push(Box::new(like.clone()));
            params.push(Box::new(format!("%.{}", t)));
            idx += 2;
        }
        if let Some(min) = min_size {
            sql.push_str(&format!(" AND size >= ?{}", idx));
            params.push(Box::new(min as i64));
            idx += 1;
        }
        if let Some(max) = max_size {
            sql.push_str(&format!(" AND size <= ?{}", idx));
            params.push(Box::new(max as i64));
            idx += 1;
        }
        if let Some(d) = date_prefix {
            sql.push_str(&format!(" AND date LIKE ?{}", idx));
            params.push(Box::new(format!("{}%", d)));
        }

        sql.push_str(" ORDER BY date DESC, name LIMIT 1000");

        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(params.iter().map(|p| p.as_ref())), |row| {
            Ok(FileMeta {
                account: row.get(0)?,
                channel: row.get(1)?,
                file_id: row.get(2)?,
                name: row.get(3)?,
                size: row.get::<_, i64>(4)? as u64,
                mime: row.get(5)?,
                date: row.get(6)?,
                msg_id: row.get(7)?,
            })
        })?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }
}
