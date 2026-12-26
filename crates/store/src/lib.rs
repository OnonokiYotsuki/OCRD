//! Translation history on the SQLite that ships with the operating system, so nothing has to
//! be bundled: `winsqlite3.dll` on Windows, `libsqlite3` elsewhere.
use serde_json::Value;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;

#[allow(non_camel_case_types)]
enum sqlite3 {}
#[allow(non_camel_case_types)]
enum stmt {}

type Authorizer = unsafe extern "C" fn(*mut c_void, c_int, *const c_char, *const c_char, *const c_char, *const c_char) -> c_int;

#[cfg_attr(windows, link(name = "winsqlite3", kind = "raw-dylib"))]
#[cfg_attr(not(windows), link(name = "sqlite3"))]
unsafe extern "C" {
    fn sqlite3_open_v2(name: *const c_char, db: *mut *mut sqlite3, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close_v2(db: *mut sqlite3) -> c_int;
    fn sqlite3_busy_timeout(db: *mut sqlite3, ms: c_int) -> c_int;
    fn sqlite3_errmsg(db: *mut sqlite3) -> *const c_char;
    fn sqlite3_prepare_v2(db: *mut sqlite3, sql: *const c_char, n: c_int, out: *mut *mut stmt, tail: *mut *const c_char) -> c_int;
    fn sqlite3_step(s: *mut stmt) -> c_int;
    fn sqlite3_finalize(s: *mut stmt) -> c_int;
    fn sqlite3_bind_text(s: *mut stmt, i: c_int, v: *const c_char, n: c_int, free: *const c_void) -> c_int;
    fn sqlite3_bind_int64(s: *mut stmt, i: c_int, v: i64) -> c_int;
    fn sqlite3_bind_double(s: *mut stmt, i: c_int, v: f64) -> c_int;
    fn sqlite3_bind_parameter_count(s: *mut stmt) -> c_int;
    fn sqlite3_progress_handler(db: *mut sqlite3, steps: c_int, f: Option<unsafe extern "C" fn(*mut c_void) -> c_int>, context: *mut c_void);
    fn sqlite3_set_authorizer(db: *mut sqlite3, f: Option<Authorizer>, context: *mut c_void) -> c_int;
    fn sqlite3_limit(db: *mut sqlite3, what: c_int, value: c_int) -> c_int;
    fn sqlite3_column_count(s: *mut stmt) -> c_int;
    fn sqlite3_column_name(s: *mut stmt, i: c_int) -> *const c_char;
    fn sqlite3_column_type(s: *mut stmt, i: c_int) -> c_int;
    fn sqlite3_column_int64(s: *mut stmt, i: c_int) -> i64;
    fn sqlite3_column_double(s: *mut stmt, i: c_int) -> f64;
    fn sqlite3_column_text(s: *mut stmt, i: c_int) -> *const u8;
    fn sqlite3_column_bytes(s: *mut stmt, i: c_int) -> c_int;
}

/// Asked again and again while a statement is at work; false ends it.
pub type GoOn = Box<dyn Fn() -> bool>;

/// A connection. Statements never leave [`Db::query`], so none is alive when it is closed.
pub struct Db {
    raw: *mut sqlite3,
    /// Bytes of an answer that are put up with.
    most: usize,
    /// SQLite keeps a pointer to what is in the outer box, which does not move with the `Db`.
    go_on: Option<Box<GoOn>>,
}

impl Drop for Db {
    fn drop(&mut self) {
        // SAFETY: opened by `open`, closed only here; null is allowed.
        unsafe { sqlite3_close_v2(self.raw) };
    }
}

struct Statement(*mut stmt);
impl Drop for Statement {
    fn drop(&mut self) {
        // SAFETY: made by `prepare`, ended only here; null is allowed.
        unsafe { sqlite3_finalize(self.0) };
    }
}

const ROW: c_int = 100;
const DONE: c_int = 101;

unsafe extern "C" fn progress(go_on: *mut c_void) -> c_int {
    // SAFETY: what `confined` has given to SQLite, together with a connection that owns it.
    let go_on = unsafe { &*(go_on as *const GoOn) };
    !go_on() as c_int
}

/// Keeps statements inside their one file. Other databases can be reached with ATTACH, which is
/// also how VACUUM INTO works; a plain VACUUM attaches a file without a name.
unsafe extern "C" fn authorize(_: *mut c_void, action: c_int, a: *const c_char, b: *const c_char, _: *const c_char, _: *const c_char) -> c_int {
    const DENY: c_int = 1;
    const PRAGMA: c_int = 19;
    const ATTACH: c_int = 24;
    const FUNCTION: c_int = 31;
    // SAFETY: SQLite passes null or text that ends with a zero.
    let text = |p: *const c_char| if p.is_null() { None } else { Some(unsafe { CStr::from_ptr(p) }.to_bytes()) };
    let bad = match action {
        // Null stands for a name that is only known later, from a parameter or an expression.
        ATTACH => text(a) != Some(b""),
        PRAGMA => text(a).is_some_and(|n| n.eq_ignore_ascii_case(b"temp_store_directory") || n.eq_ignore_ascii_case(b"data_store_directory")),
        FUNCTION => text(b).is_some_and(|n| n.eq_ignore_ascii_case(b"load_extension")),
        _ => false,
    };
    if bad { DENY } else { 0 }
}

impl Db {
    pub fn open(path: &Path) -> Result<Db, String> {
        let name = path.to_str().ok_or("invalid file name")?;
        let name = CString::new(name).map_err(|e| e.to_string())?;
        let mut raw = std::ptr::null_mut();
        // READWRITE | CREATE | FULLMUTEX
        let rc = unsafe { sqlite3_open_v2(name.as_ptr(), &mut raw, 0x2 | 0x4 | 0x10000, std::ptr::null()) };
        // Even a connection that failed has to be closed.
        let db = Db { raw, most: usize::MAX, go_on: None };
        if rc != 0 || raw.is_null() {
            return Err(db.error());
        }
        unsafe { sqlite3_busy_timeout(db.raw, 3000) };
        Ok(db)
    }

    /// For statements that somebody else has written: they reach no other file, their results are
    /// limited, and they end when `go_on` says so.
    pub fn confined(path: &Path, go_on: GoOn) -> Result<Db, String> {
        let mut db = Db::open(path)?;
        db.most = 32 << 20;
        let go_on = db.go_on.insert(Box::new(go_on));
        let context = &raw const **go_on as *mut c_void;
        // SAFETY: the callbacks have the signatures SQLite asks for, and `context` lives as long
        // as the connection.
        unsafe {
            sqlite3_progress_handler(db.raw, 4000, Some(progress), context);
            if sqlite3_set_authorizer(db.raw, Some(authorize), std::ptr::null_mut()) != 0 {
                return Err(db.error());
            }
            // LENGTH: of a text, a blob or a row.
            sqlite3_limit(db.raw, 0, db.most as c_int);
        }
        Ok(db)
    }

    fn error(&self) -> String {
        // SAFETY: the text belongs to the connection and is copied before the next call.
        let text = if self.raw.is_null() { std::ptr::null() } else { unsafe { sqlite3_errmsg(self.raw) } };
        if text.is_null() { "out of memory".into() } else { unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned() }
    }

    /// Runs one statement and returns its rows as JSON objects.
    pub fn query(&self, sql: &str, params: &[Value]) -> Result<Vec<Value>, String> {
        let sql = CString::new(sql).map_err(|e| e.to_string())?;
        let mut s = std::ptr::null_mut();
        // SAFETY: the connection is open, and the text is SQLite's only until the call returns.
        if unsafe { sqlite3_prepare_v2(self.raw, sql.as_ptr(), -1, &mut s, std::ptr::null_mut()) } != 0 {
            return Err(self.error());
        }
        let s = Statement(s);
        // Nothing but spaces or a comment.
        if s.0.is_null() {
            return Ok(vec![]);
        }
        let wanted = unsafe { sqlite3_bind_parameter_count(s.0) }.max(0) as usize;
        for (p, i) in params.iter().take(wanted).zip(1..) {
            // SAFETY: the statement is alive and was not started yet. TRANSIENT (-1) makes SQLite
            // take its own copy of a text before the call returns.
            let rc = unsafe {
                match p {
                    Value::Null => 0,
                    Value::Bool(b) => sqlite3_bind_int64(s.0, i, *b as i64),
                    Value::Number(n) if n.is_i64() => sqlite3_bind_int64(s.0, i, n.as_i64().unwrap_or(0)),
                    Value::Number(n) => sqlite3_bind_double(s.0, i, n.as_f64().unwrap_or(0.0)),
                    v => {
                        let t = v.as_str().map_or_else(|| v.to_string(), str::to_string);
                        let n = c_int::try_from(t.len()).map_err(|_| "the text is too long")?;
                        sqlite3_bind_text(s.0, i, t.as_ptr().cast(), n, -1isize as *const c_void)
                    }
                }
            };
            if rc != 0 {
                return Err(self.error());
            }
        }
        let (mut rows, mut size) = (Vec::new(), 0);
        loop {
            match unsafe { sqlite3_step(s.0) } {
                // SAFETY: the statement has just arrived at a row.
                ROW => rows.push(unsafe { row(s.0, &mut size) }),
                DONE => return Ok(rows),
                _ => return Err(self.error()),
            }
            if size > self.most {
                return Err("the result is too large".into());
            }
        }
    }
}

/// The row a statement is at. `size` grows by about what it needs in memory.
///
/// # Safety
/// The last step of the statement must have been a row.
unsafe fn row(s: *mut stmt, size: &mut usize) -> Value {
    let mut o = serde_json::Map::new();
    // SAFETY: the columns exist, and what SQLite returns is copied before the next call.
    unsafe {
        for i in 0..sqlite3_column_count(s) {
            let v = match sqlite3_column_type(s, i) {
                1 => sqlite3_column_int64(s, i).into(),
                2 => sqlite3_column_double(s, i).into(),
                5 => Value::Null,
                _ => {
                    // In this order: the first call converts, the second counts the result.
                    let p = sqlite3_column_text(s, i);
                    let n = sqlite3_column_bytes(s, i).max(0) as usize;
                    *size += n;
                    if p.is_null() { Value::Null } else { String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned().into() }
                }
            };
            // Null when there was no memory for the name.
            let name = sqlite3_column_name(s, i);
            let name = if name.is_null() { format!("column {i}") } else { CStr::from_ptr(name).to_string_lossy().into_owned() };
            *size += 32 + name.len();
            o.insert(name, v);
        }
    }
    Value::Object(o)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Record {
    pub id: i64,
    /// Milliseconds since the epoch.
    pub at: i64,
    pub from: String,
    pub to: String,
    pub service: String,
    pub text: String,
    pub result: String,
}

pub struct History(Db);

impl History {
    pub fn open(path: &Path) -> Result<History, String> {
        let db = Db::open(path)?;
        db.query("PRAGMA journal_mode=WAL", &[])?;
        db.query("PRAGMA synchronous=NORMAL", &[])?;
        db.query("CREATE TABLE IF NOT EXISTS history(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, source TEXT NOT NULL, target TEXT NOT NULL, service TEXT NOT NULL, text TEXT NOT NULL, result TEXT NOT NULL)", &[])?;
        db.query("CREATE INDEX IF NOT EXISTS history_at ON history(at)", &[])?;
        Ok(History(db))
    }

    /// Repeating the latest look-up updates it instead of adding a duplicate.
    pub fn add(&self, r: &Record) -> Result<(), String> {
        let last = self.0.query("SELECT id FROM (SELECT id, service, text, target FROM history ORDER BY at DESC, id DESC LIMIT 12) WHERE service=? AND text=? AND target=?", &[r.service.clone().into(), r.text.clone().into(), r.to.clone().into()])?;
        if let Some(id) = last.first().and_then(|v| v["id"].as_i64()) {
            self.0.query("UPDATE history SET result=?, at=? WHERE id=?", &[r.result.clone().into(), r.at.into(), id.into()])?;
            return Ok(());
        }
        self.0.query("INSERT INTO history(at, source, target, service, text, result) VALUES(?,?,?,?,?,?)", &[r.at.into(), r.from.clone().into(), r.to.clone().into(), r.service.clone().into(), r.text.clone().into(), r.result.clone().into()])?;
        Ok(())
    }

    /// Newest first, continuing after the record `last` if there is one.
    pub fn list(&self, search: &str, last: Option<&Record>, limit: i64) -> Result<Vec<Record>, String> {
        let like = format!("%{}%", search.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
        let rows = self.0.query("SELECT * FROM history WHERE (at, id) < (?, ?) AND (text LIKE ? ESCAPE '\\' OR result LIKE ? ESCAPE '\\') ORDER BY at DESC, id DESC LIMIT ?", &[last.map_or(i64::MAX, |r| r.at).into(), last.map_or(i64::MAX, |r| r.id).into(), like.clone().into(), like.into(), limit.into()])?;
        let s = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
        Ok(rows.iter().map(|v| Record { id: v["id"].as_i64().unwrap_or(0), at: v["at"].as_i64().unwrap_or(0), from: s(v, "source"), to: s(v, "target"), service: s(v, "service"), text: s(v, "text"), result: s(v, "result") }).collect())
    }
    /// Imports history entries from a Pot 3.x database and returns how many entries were new.
    pub fn import_pot3(&self, path: &Path) -> Result<usize, String> {
        self.merge(path, "SELECT text, source, target, service, result, timestamp AS at FROM history ORDER BY id")
    }
    /// Adds what a backup of this program's history has and this one lacks.
    pub fn import(&self, path: &Path) -> Result<usize, String> {
        self.merge(path, "SELECT text, source, target, service, result, at FROM history ORDER BY id")
    }
    fn merge(&self, path: &Path, select: &str) -> Result<usize, String> {
        let rows = Db::open(path)?.query(select, &[])?;
        let count = || Ok::<_, String>(self.0.query("SELECT count(*) AS n FROM history", &[])?[0]["n"].as_i64().unwrap_or(0));
        let before = count()?;
        self.0.query("BEGIN", &[])?;
        for v in &rows {
            let s = |k: &str| Value::String(v[k].as_str().map_or_else(|| v[k].to_string(), str::to_string));
            let at = v["at"].as_i64().or_else(|| v["at"].as_str()?.parse().ok()).unwrap_or(0);
            // Instance suffixes ("openai@x1y2") mean nothing here.
            let service = s("service").as_str().and_then(|s| s.split('@').next()).unwrap_or_default().to_string();
            let sql = "INSERT INTO history(at, source, target, service, text, result) SELECT ?1,?2,?3,?4,?5,?6 WHERE NOT EXISTS (SELECT 1 FROM history WHERE at=?1 AND service=?4 AND text=?5)";
            if let Err(e) = self.0.query(sql, &[at.into(), s("source"), s("target"), service.into(), s("text"), s("result")]) {
                let _ = self.0.query("ROLLBACK", &[]);
                return Err(e);
            }
        }
        self.0.query("COMMIT", &[])?;
        Ok((count()? - before) as usize)
    }
    /// Writes a complete copy, whatever other processes are doing with the original.
    pub fn copy_to(&self, path: &Path) -> Result<(), String> {
        let _ = std::fs::remove_file(path);
        self.0.query("VACUUM INTO ?", &[path.to_string_lossy().into_owned().into()]).map(drop)
    }
    pub fn delete(&self, id: i64) -> Result<(), String> {
        self.0.query("DELETE FROM history WHERE id=?", &[id.into()]).map(drop)
    }
    pub fn clear(&self) -> Result<(), String> {
        self.0.query("DELETE FROM history", &[])?;
        self.0.query("VACUUM", &[]).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_round_trip() {
        let path = std::env::temp_dir().join(format!("ocrd-store-{}.db", std::process::id()));
        let h = History::open(&path).unwrap();
        let r = |text: &str, result: &str| Record { at: 5, from: "en".into(), to: "zh_cn".into(), service: "yandex".into(), text: text.into(), result: result.into(), id: 0 };
        for x in [r("hello", "你好"), r("100%", "百分百"), r("it's", "它"), r("hello", "您好")] {
            h.add(&x).unwrap();
        }
        let all = h.list("", None, 10).unwrap();
        assert_eq!(all.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["it's", "100%", "hello"]);
        assert_eq!(all[2].result, "您好");
        assert_eq!(h.list("%", None, 10).unwrap().len(), 1);
        assert_eq!(h.list("您", None, 10).unwrap().len(), 1);
        assert_eq!(h.list("", Some(&all[0]), 1).unwrap()[0].text, "100%");
        // A backup brings back what was deleted, in its old place, and nothing twice.
        let copy = path.with_extension("copy");
        h.copy_to(&copy).unwrap();
        h.add(&Record { at: 9, ..r("newer", "新") }).unwrap();
        h.delete(all[1].id).unwrap();
        assert_eq!((h.import(&copy), h.import(&copy)), (Ok(1), Ok(0)));
        assert_eq!(h.list("", None, 10).unwrap().iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["newer", "100%", "it's", "hello"]);
        std::fs::remove_file(copy).unwrap();
        h.clear().unwrap();
        assert!(h.list("", None, 10).unwrap().is_empty());
        assert!(h.0.query("SELECT nope", &[]).unwrap_err().contains("nope"));
        drop(h);
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
        }
    }

    struct Folder(std::path::PathBuf);
    impl Folder {
        fn new(name: &str) -> Folder {
            let d = std::env::temp_dir().join(format!("ocrd-store-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            Folder(d)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn odd_statements_and_parameters_are_no_trouble() {
        let d = Folder::new("odd");
        let db = Db::open(&d.0.join("a.db")).unwrap();
        for nothing in ["", "  \n", "-- only a comment", ";"] {
            assert_eq!(db.query(nothing, &[1.into()]), Ok(vec![]), "{nothing:?}");
        }
        assert!(db.query("SELECT\0 1", &[]).is_err() && db.query("SELEC 1", &[]).is_err());
        // More parameters than places, fewer, and of every kind.
        assert_eq!(db.query("SELECT ? AS a", &[1.into(), 2.into(), 3.into()]).unwrap()[0]["a"], 1);
        assert_eq!(db.query("SELECT ? AS a, ? AS b", &[true.into()]).unwrap()[0], serde_json::json!({ "a": 1, "b": null }));
        assert_eq!(db.query("SELECT ?1 AS a, ?2 AS b, ?3 AS c", &[2.5.into(), "字\0字".into(), Value::Null]).unwrap()[0], serde_json::json!({ "a": 2.5, "b": "字\0字", "c": null }));
        assert_eq!(db.query("SELECT x'' AS a, x'e5ad97' AS b, '' AS c", &[]).unwrap()[0], serde_json::json!({ "a": "", "b": "字", "c": "" }));
        assert!(Db::open(&d.0.join("no/such/folder/a.db")).is_err());
        std::fs::write(d.0.join("not.db"), vec![7u8; 5000]).unwrap();
        assert!(Db::open(&d.0.join("not.db")).and_then(|d| d.query("SELECT * FROM sqlite_master", &[])).is_err());
    }

    #[test]
    fn a_confined_database_stays_in_its_file() {
        let d = Folder::new("confined");
        let other = d.0.join("other.db");
        Db::open(&other).unwrap().query("CREATE TABLE secret(a)", &[]).unwrap();
        let db = Db::confined(&d.0.join("own.db"), Box::new(|| true)).unwrap();
        db.query("CREATE TABLE t(a)", &[]).unwrap();
        db.query("INSERT INTO t VALUES(1)", &[]).unwrap();
        let (new, path) = (d.0.join("new.db"), other.to_string_lossy().replace('\\', "/"));
        for (sql, params) in [
            (format!("ATTACH DATABASE '{path}' AS o"), vec![]),
            (format!("ATTACH '{path}' || '' AS o"), vec![]),
            ("ATTACH ? AS o".into(), vec![Value::from(path.clone())]),
            (format!("VACUUM INTO '{}'", new.display()), vec![]),
            ("VACUUM INTO ?".into(), vec![Value::from(new.to_string_lossy().into_owned())]),
            ("SELECT load_extension('x')".into(), vec![]),
        ] {
            assert!(db.query(&sql, &params).is_err(), "{sql}");
        }
        assert!(!new.exists() && db.query("SELECT * FROM o.secret", &[]).is_err());
        // What does not leave the file still works.
        db.query("VACUUM", &[]).unwrap();
        assert_eq!(db.query("SELECT a FROM t", &[]).unwrap().len(), 1);
    }

    #[test]
    fn a_confined_database_ends_when_it_is_told_to() {
        let d = Folder::new("ends");
        let started = std::time::Instant::now();
        let db = Db::confined(&d.0.join("a.db"), Box::new(move || started.elapsed().as_millis() < 100)).unwrap();
        // Moving it does not move what SQLite points to.
        let db = Box::new(db);
        let endless = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT count(*) FROM n";
        assert!(db.query(endless, &[]).is_err() && started.elapsed().as_secs() < 5);
        let db = Db::confined(&d.0.join("a.db"), Box::new(|| true)).unwrap();
        assert!(db.query("SELECT zeroblob(1000000000)", &[]).is_err());
        assert!(db.query("WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT hex(zeroblob(500000)) FROM n", &[]).unwrap_err().contains("too large"));
    }
}
