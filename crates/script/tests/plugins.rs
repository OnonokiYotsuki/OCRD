//! Exercises everything the original Pot offers its plugins, against a fake network.
use ocrd_core::{plugin::Plugin, ports::HttpRequest, provider::Job};
use ocrd_script::{Host, Output, Reply, run};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

struct World {
    dir: PathBuf,
    sent: Rc<RefCell<Vec<HttpRequest>>>,
    partial: Rc<RefCell<Vec<String>>>,
    /// What the plugin wanted to run.
    launched: Rc<RefCell<Vec<String>>>,
    /// When nobody waits for the result any more.
    until: Option<Instant>,
}
impl World {
    fn new(name: &str) -> World {
        let dir = std::env::temp_dir().join(format!("ocrd-script-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        World { dir, sent: Default::default(), partial: Default::default(), launched: Default::default(), until: None }
    }
    fn run(&self, kind: &str, script: &str, job: Job, reply: &'static str) -> Result<String, String> {
        let info = format!(r#"{{"id":"plugin.test","plugin_type":"{kind}","display":"Test"}}"#);
        let plugin = Plugin::parse(&info, script.into(), self.dir.display().to_string()).unwrap();
        let (sent, partial, launched, until) = (self.sent.clone(), self.partial.clone(), self.launched.clone(), self.until);
        let wanted = move || until.is_none_or(|t| Instant::now() < t);
        let host = Host {
            fetch: Rc::new(move |r| {
                sent.borrow_mut().push(r.clone());
                if r.url.contains("offline") {
                    return Err("no network".into());
                }
                Ok(Reply { status: if r.url.contains("missing") { 404 } else { 200 }, headers: vec![("X-Kind".into(), "test".into())], body: reply.into() })
            }),
            run: Rc::new(move |l| {
                launched.borrow_mut().push(format!("{} {:?} {}", l.program, l.args, l.time > Duration::from_secs(80)));
                if l.program == "forbidden" { Err("not allowed".into()) } else { Ok(Output { stdout: l.dir.join("x").exists().to_string(), stderr: "e".into(), code: 3 }) }
            }),
            pause: Rc::new(move |t| {
                std::thread::sleep(t);
                wanted()
            }),
            partial: Rc::new(move |t| partial.borrow_mut().push(t)),
            random: Rc::new(|b| b.iter_mut().enumerate().for_each(|(i, b)| *b = i as u8)),
            cache_dir: self.dir.join("cache"),
        };
        run(&plugin, &job, host)
    }
    fn eval(&self, expression: &str) -> String {
        self.run("translate", &format!("async function translate(text, from, to, options) {{ const {{ config, utils, detect }} = options; {expression} }}"), Job { text: "hello".into(), from: "en".into(), to: "zh".into(), ..Job::default() }, r#"{"a":[1,"二"]}"#).unwrap_or_else(|e| format!("ERR {e}"))
    }
    fn last(&self) -> (String, String, String) {
        let s = self.sent.borrow();
        let r = s.last().unwrap();
        let kind = r.headers.iter().find(|h| h.0.eq_ignore_ascii_case("content-type")).map(|h| h.1.clone()).unwrap_or_default();
        (format!("{} {}", r.method, r.url), kind, String::from_utf8_lossy(&r.body).into_owned())
    }
}
impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
#[test]
fn requests() {
    let w = World::new("requests");
    assert_eq!(w.eval("const r = await utils.tauriFetch('https://x.test/a b?q=二', { query: { k: 'v w' } }); return r.data.a[1] + r.status + r.ok + r.headers['x-kind'] + r.rawHeaders['x-kind'][0]"), "二200truetesttest");
    assert_eq!(w.last().0, "GET https://x.test/a%20b?q=%E4%BA%8C&k=v+w");
    w.eval("return (await utils.http.fetch('https://x.test', { method: 'POST', body: utils.http.Body.json({ a: '字' }) })).data");
    assert_eq!(w.last(), ("POST https://x.test".into(), "application/json".into(), r#"{"a":"字"}"#.into()));
    w.eval("await utils.tauriFetch('https://x.test', { method: 'post', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: { type: 'Form', payload: { a: '1 2', b: '字&' } } })");
    assert_eq!(w.last(), ("POST https://x.test".into(), "application/x-www-form-urlencoded".into(), "a=1+2&b=%E5%AD%97%26".into()));
    w.eval("await utils.tauriFetch('https://x.test', { method: 'POST', body: Body.form({ file: { file: [65, 66], mime: 'image/png', fileName: 'a.png' }, k: 'v' }) })");
    let (_, kind, body) = w.last();
    assert!(kind.starts_with("multipart/form-data; boundary=") && body.contains("filename=\"a.png\"\r\nContent-Type: image/png\r\n\r\nAB\r\n") && body.contains("name=\"k\"\r\n\r\nv\r\n"), "{kind} {body}");
    assert_eq!(w.eval("return (await utils.tauriFetch('https://x.test', { responseType: utils.http.ResponseType.Text })).data"), r#"{"a":[1,"二"]}"#);
    assert_eq!(w.eval("return String((await utils.tauriFetch('https://x.test', { responseType: 3 })).data.length)"), "15");
    assert_eq!(w.eval("return (await utils.tauriFetch('https://missing.test')).ok"), "false");
    assert_eq!(w.eval("await utils.tauriFetch('https://offline.test')"), "ERR no network");
    assert_eq!(w.eval("const r = await window.fetch('https://x.test', { method: 'POST', body: new URLSearchParams({ a: 1 }) }); return (await r.json()).a[1] + r.headers.get('X-Kind')"), "二test");
    assert_eq!(w.last().2, "a=1");
    assert_eq!(w.eval("const r = (await fetch('https://x.test')).body.getReader(); let n = 0; for (;;) { const { done, value } = await r.read(); if (done) return new TextDecoder().decode(new Uint8Array(3).fill(65)) + n; n += value.length }"), "AAA15");
}

#[test]
fn browser_pieces() {
    let w = World::new("browser");
    assert_eq!(w.eval("return btoa('\\xff\\x00a') + atob('aGk=') + [...new TextEncoder().encode('字😀')].join()"), "/wBhhi229,173,151,240,159,152,128");
    assert_eq!(w.eval("return new TextDecoder().decode(new TextEncoder().encode('字😀'))"), "字😀");
    assert_eq!(w.eval("return crypto.randomUUID()"), "00010203-0405-4607-8809-0a0b0c0d0e0f");
    assert_eq!(w.eval("const u = new URL('/b?x=1', 'https://a.test/c'); u.searchParams.append('y', '2 3'); return u.href"), "https://a.test/b?x=1&y=2+3");
    assert_eq!(w.eval("let n = 0; const t = setInterval(() => n++, 10); await new Promise(r => setTimeout(r, 65)); clearInterval(t); return n >= 3 ? 'ticked' : 'only ' + n"), "ticked");
}

#[test]
fn crypto_js() {
    let w = World::new("crypto");
    assert_eq!(w.eval("return utils.CryptoJS.MD5('hello').toString()"), "5d41402abc4b2a76b9719d911017c592");
    assert_eq!(w.eval("const C = utils.CryptoJS; return C.enc.Base64.stringify(C.HmacSHA256('a', 'k'))"), "eNqRUR5nVYf1ud94vt669VYNoqu4gWLuh13N90SVHZ4=");
    assert_eq!(w.eval("const { AES, enc, mode, pad } = utils.CryptoJS; const o = { iv: enc.Utf8.parse('1234567890123456'), mode: mode.CBC, padding: pad.Pkcs7 }, k = enc.Utf8.parse('abcdefghijklmnop'); return AES.decrypt(AES.encrypt('秘密', k, o).toString(), k, o).toString(enc.Utf8)"), "秘密");
}

#[test]
fn files_databases_programs() {
    let w = World::new("files");
    std::fs::write(w.dir.join("note.txt"), "内容").unwrap();
    assert_eq!(w.eval("return await utils.readTextFile(`${utils.pluginDir}/note.txt`) + (await utils.readBinaryFile('note.txt')).length"), "内容6");
    assert_eq!(w.eval("const db = await utils.Database.load(`sqlite:${utils.pluginDir}/d.db`); await db.execute('CREATE TABLE t(a, b)'); await db.execute('INSERT INTO t VALUES ($1, $2)', ['x', 7]); const r = await db.select('SELECT * FROM t WHERE a = $1', ['x']); await db.close(); return r[0].a + r[0].b"), "x7");
    assert_eq!(w.eval("const r = await utils.run('x.exe', ['a b', 1]); return r.stdout + r.stderr + r.status"), "falsee3");
    assert_eq!(*w.launched.borrow(), [r#"x.exe ["a b", "1"] true"#]);
    assert_eq!(w.eval("await utils.run('forbidden')"), "ERR not allowed");
}

#[test]
fn a_plugin_stays_in_its_folder() {
    let w = World::new("inside");
    let outside = std::env::temp_dir().join(format!("ocrd-script-outside-{}", std::process::id()));
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("secret.txt"), "geheim").unwrap();
    let there = outside.to_string_lossy().replace('\\', "/");
    std::fs::create_dir_all(w.dir.join("cache")).unwrap();
    std::fs::write(w.dir.join("note.txt"), "a").unwrap();
    let name = outside.file_name().unwrap().to_string_lossy().into_owned();
    for open in [
        format!("await utils.readTextFile('{there}/secret.txt')"),
        format!("await utils.readTextFile('../{name}/secret.txt')"),
        format!("String((await utils.readBinaryFile(utils.pluginDir + '/../{name}/secret.txt')).length)"),
        format!("await utils.readTextFile('../../{name}/secret.txt', {{ dir: utils.BaseDirectory.AppCache }})"),
        format!("const d = await utils.Database.load('sqlite:{there}/new.db'); await d.execute('CREATE TABLE t(a)')"),
        format!("const d = await utils.Database.load('sqlite:own.db'); await d.execute(\"ATTACH '{there}/new.db' AS o\")"),
        format!("const d = await utils.Database.load('sqlite:own.db'); await d.execute(\"VACUUM INTO '{there}/new.db'\")"),
    ] {
        let r = w.eval(&format!("{} {open}", if open.starts_with("const") { "" } else { "return" }));
        assert!(r.starts_with("ERR ") && !r.contains("geheim"), "{open}: {r}");
    }
    assert!(!outside.join("new.db").exists());
    // The user can point it to a file.
    let config = [("dictionary".to_string(), format!("{there}/secret.txt"))].into();
    let r = w.run("translate", "async function translate(text, from, to, { config, utils }) { return await utils.readTextFile(config.dictionary) }", Job { config, ..Job::default() }, "");
    assert_eq!(r, Ok("geheim".into()));
    // The spelling with the folders of the original Pot.
    assert_eq!(w.eval("const d = await utils.Database.load('sqlite:plugins/translate/plugin.test/d.db'); await d.execute('CREATE TABLE t(a)'); return String((await d.select('SELECT * FROM t')).length)"), "0");
    assert!(w.dir.join("d.db").exists());
    std::fs::remove_dir_all(outside).unwrap();
}

#[test]
fn a_plugin_ends_when_nobody_waits_for_it() {
    for busy in ["for (;;) ;", "await new Promise(r => setTimeout(r, 60000))", "const d = await utils.Database.load('sqlite:d.db'); await d.select('WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT count(*) FROM n')", "const again = () => Promise.resolve().then(again); await again()"] {
        let mut w = World::new("ends");
        let started = Instant::now();
        w.until = Some(started + Duration::from_millis(200));
        let r = w.eval(busy);
        assert!(r.starts_with("ERR ") && started.elapsed() < Duration::from_secs(3), "{busy}: {r} after {:?}", started.elapsed());
    }
}

#[test]
fn results_and_failures() {
    let w = World::new("results");
    assert_eq!(w.eval("options.setResult('一'); options.setResult('一二'); return '一二三'"), "一二三");
    assert_eq!(*w.partial.borrow(), ["一", "一二"]);
    let dictionary = "return { pronunciations: [{ region: 'US', symbol: '/a/' }], explanations: [{ trait: 'n.', explains: ['甲', '乙<br>'] }], sentence: [{ source: '<b>One</b>', target: '一' }] }";
    assert_eq!(w.eval(dictionary), "US /a/\nn. 甲; 乙\nOne\n一");
    assert_eq!(w.eval("throw 'plain'"), "ERR plain");
    assert_eq!(w.eval("throw new Error('object')"), "ERR object");
    assert_eq!(w.eval("throw { code: 5 }"), r#"ERR {"code":5}"#);
    assert_eq!(w.eval("await new Promise(() => {})"), "ERR the plugin ended without a result");
    assert!(w.run("translate", "async function nothing() {}", Job::default(), "").unwrap_err().contains("translate"));
    assert!(w.run("translate", "this is not javascript", Job::default(), "").is_err());
    let job = Job { image: "QUJD".into(), from: "eng".into(), config: [("k".to_string(), "v".to_string())].into(), ..Job::default() };
    assert_eq!(w.run("recognize", "async function recognize(image, lang, { config, utils }) { return image + lang + config.k + (await utils.readTextFile(utils.cacheDir + 'pot_screenshot_cut.png')) }", job, ""), Ok("QUJDengvABC".into()));
    assert!(!w.dir.join("cache/pot_screenshot_cut.png").exists(), "the picture stays on the disk");
    let job = Job { text: "a".into(), result: "b".into(), ..Job::default() };
    assert_eq!(w.run("collection", "async function collection(source, target) { return source + target }", job, ""), Ok("ab".into()));
}
