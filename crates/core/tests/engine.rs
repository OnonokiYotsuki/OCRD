use ocrd_core::{
    config::{Config, Service},
    ports::HttpEvent::*,
    provider::{Fail, Job, Output, Run},
    registry::{Kind, Registry},
    session::{Effect, Session, State},
};

fn job(text: &str, cfg: &[(&str, &str)]) -> Job {
    Job { text: text.into(), from: "auto".into(), to: "zh_cn".into(), detected: "en".into(), config: cfg.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() }
}
fn run(id: &str, j: Job) -> (Run, Output) {
    let mut r = Run::new(Registry::bundled().get(id).unwrap().clone(), j);
    let o = r.start();
    (r, o)
}
fn send(o: Output) -> ocrd_core::ports::HttpRequest {
    match o {
        Output::Send(r) => r,
        o => panic!("expected a request, got {o:?}"),
    }
}
fn feed(r: &mut Run, status: u16, body: &str) -> Output {
    r.on_http(Head(status));
    r.on_http(Data(body.as_bytes().to_vec()));
    r.on_http(End(Ok(())))
}

#[test]
fn every_bundled_provider_builds_its_requests() {
    let reg = Registry::bundled();
    let mut n = 0;
    for kind in [Kind::Translate, Kind::Recognize, Kind::Collect] {
        for p in reg.of_kind(kind).filter(|p| p.spec["engine"].is_null()) {
            let mut j = job("hello", &[]);
            j.config = p.fields.iter().map(|f| (f.key.clone(), if f.default.is_empty() { "a.b".into() } else { f.default.clone() })).collect();
            j.config.remove("extra");
            j.image = "AQID".into();
            if kind != Kind::Translate {
                j.to.clear();
            }
            let mut r = Run::new(p.clone(), j);
            let mut out = r.start();
            // Walk through token steps with a reply that satisfies any of them.
            for _ in 0..3 {
                let req = send(out);
                if let Some(c) = &req.program {
                    assert!(!c.names.is_empty() && !c.args.concat().contains("${") && !c.args.is_empty(), "{}: {c:?}", p.id);
                    break;
                }
                assert!(req.url.starts_with("http") && !req.url.contains("${") && !req.url.contains("//api//"), "{}: {}", p.id, req.url);
                out = feed(&mut r, 200, r#"{"access_token":"t","data":{"id":"5"}}"#);
                if !matches!(out, Output::Send(_)) {
                    break;
                }
            }
            n += 1;
        }
    }
    assert!(n >= 40, "{n}");
}

#[test]
fn streams_across_awkward_chunk_boundaries() {
    let (mut r, o) = run("openai", job("hi", &[("apiKey", "k"), ("model", "m"), ("url", "x.test/v1/"), ("extra", r#"{"temperature":0.2}"#)]));
    let req = send(o);
    assert_eq!(req.url, "https://x.test/v1/chat/completions");
    let body: serde_json::Value = serde_json::from_slice(&req.body).unwrap();
    assert_eq!((&body["temperature"], &body["messages"][1]["content"]), (&0.2.into(), &"hi".into()));
    assert!(body["messages"][0]["content"].as_str().unwrap().contains("Simplified Chinese"));
    r.on_http(Head(200));
    let wire = "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"<think>x</think>你\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"好🙂\"}}]}\r\n\r\ndata: [DONE]\n\n";
    let mut last = String::new();
    for b in wire.as_bytes().chunks(3) {
        if let Output::Partial(t) = r.on_http(Data(b.to_vec())) {
            assert!(!t.contains('\u{FFFD}') && !t.contains("think"));
            last = t;
        }
    }
    assert_eq!(last, "你好🙂");
    assert_eq!(r.on_http(End(Ok(()))), Output::Done("你好🙂".into()));
}

#[test]
fn recognition_programs_on_this_computer() {
    use ocrd_core::ports::PICTURE;
    let picture = |cfg: &[(&str, &str)], paragraphs: bool| Job { text: String::new(), to: String::new(), detected: "auto".into(), image: "AQID".into(), paragraphs, ..job("", cfg) };
    // Boxes with something in front of them: a paragraph of two lines, then a menu of two entries.
    let row = |x: i32, y: i32, w: i32, s: &str| serde_json::json!({"box": [[x, y], [x + w, y], [x + w, y + 20], [x, y + 20]], "score": 0.9, "text": s});
    let answer = serde_json::json!({"code": 100, "data": [row(0, 25, 200, "jumps over the lazy"), row(0, 0, 205, "The quick brown fox"), row(0, 50, 40, "dog."), row(0, 300, 40, "Edit"), row(0, 340, 40, "View")]});
    for (paragraphs, text) in [(true, "The quick brown fox jumps over the lazy dog.\nEdit\nView"), (false, "The quick brown fox\njumps over the lazy\ndog.\nEdit\nView")] {
        let (mut r, o) = run("ocr_rapid", picture(&[("args", "--numThread=4 \"--models=D:/my models\"")], paragraphs));
        let c = *send(o).program.unwrap();
        assert_eq!(c.args, [format!("--image_path={PICTURE}"), "--numThread=4".into(), "--models=D:/my models".into()]);
        assert_eq!((&c.names[0][..], &c.picture[..]), ("RapidOCR-json.exe", &[1u8, 2, 3][..]));
        assert_eq!(feed(&mut r, 200, &format!("RapidOCR-json v0.2.0\nOCR init completed.\n{answer}\n")), Output::Done(text.into()));
    }
    let (mut r, _) = run("ocr_paddle_json", picture(&[("program", "\"D:\\x\\PaddleOCR-json.exe\"")], true));
    assert_eq!(feed(&mut r, 200, "init\n{\"code\":101,\"data\":\"No text found in image.\"}"), Output::Done(String::new()));
    let (mut r, _) = run("ocr_paddle_json", picture(&[], true));
    assert_eq!(feed(&mut r, 200, "{\"code\":200,\"data\":\"Image path dose not exist.\"}"), Output::Failed(Fail::Service("Image path dose not exist.".into())));
    // Tesseract reads the picture from its input and puts spaces between Chinese characters.
    let (mut r, o) = run("ocr_tesseract", Job { from: "ja".into(), ..picture(&[], true) });
    let req = send(o);
    assert_eq!((req.body, req.program.unwrap().args.join(" ")), (vec![1, 2, 3], "stdin stdout -l jpn".into()));
    assert_eq!(feed(&mut r, 200, "你 好 , world 再 见\n\n第 二 段\n\u{c}"), Output::Done("你好 , world 再见\n\n第二段".into()));
    // Umi-OCR runs all the time and has an interface like a server.
    let (mut r, o) = run("ocr_umi", picture(&[], true));
    let req = send(o);
    let body: serde_json::Value = serde_json::from_slice(&req.body).unwrap();
    assert_eq!((&req.url[..], &body["options"]["tbpu.parser"], &body["base64"]), ("http://127.0.0.1:1224/api/ocr", &"multi_para".into(), &"AQID".into()));
    assert_eq!(feed(&mut r, 200, r#"{"code":100,"data":"第一段\n第二段"}"#), Output::Done("第一段\n第二段".into()));
    let (mut r, _) = run("ocr_umi", picture(&[], true));
    assert_eq!(feed(&mut r, 200, r#"{"code":902,"data":"engine failed"}"#), Output::Failed(Fail::Service("engine failed".into())));
    let (mut r, _) = run("ocr_umi", picture(&[], true));
    let Output::Failed(Fail::Service(e)) = r.on_http(End(Err("refused".into()))) else { panic!() };
    assert!(e.contains("Umi-OCR") && e.ends_with("refused"));
    // Small vision models want exactly the words they were trained with.
    for (model, ask) in [("glm-ocr:latest", "Text Recognition:"), ("deepseek-ocr", "Free OCR."), ("PaddleOCR-VL-1.6", "OCR:")] {
        let (_, o) = run("ocr_local_ai", picture(&[("model", model)], true));
        let body: serde_json::Value = serde_json::from_slice(&send(o).body).unwrap();
        assert_eq!(body["messages"][0]["content"][1]["text"], ask);
    }
}

#[test]
fn plugins_that_are_programs() {
    let make = |command: serde_json::Value, response: serde_json::Value| {
        let mut p = ocrd_core::registry::Provider::parse(&serde_json::json!({"id": "x", "name": "X", "languages": "@iso", "fields": [{"key": "tone", "optional": true}], "command": command, "response": response})).unwrap();
        p.dir = "D:/plugins/x".into();
        std::sync::Arc::new(p)
    };
    let p = make(serde_json::json!({"program": "python", "args": ["${dir}/main.py", ["--tone", "${config.tone}"]], "json": {"text": "${text}", "to": "${to}"}, "env": {"MODE": "fast"}}), serde_json::json!({"stream": "ndjson", "delta": "delta", "text": "text"}));
    let mut r = Run::new(p.clone(), job("say \"hi\"", &[]));
    let req = send(r.start());
    let c = req.program.unwrap();
    assert_eq!((c.args.clone(), c.dir.as_str(), c.env.clone()), (vec!["D:/plugins/x/main.py".to_string()], "D:/plugins/x", vec![("MODE".into(), "fast".into())]));
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&req.body).unwrap(), serde_json::json!({"text": "say \"hi\"", "to": "zh"}));
    r.on_http(Head(200));
    assert_eq!(r.on_http(Data("{\"delta\":\"你\"}\n{\"del".into())), Output::Partial("你".into()));
    assert_eq!(r.on_http(Data("ta\":\"好\"}\n".into())), Output::Partial("你好".into()));
    assert_eq!(r.on_http(End(Ok(()))), Output::Done("你好".into()));
    let mut r = Run::new(p, job("x", &[("tone", "formal")]));
    assert_eq!(send(r.start()).program.unwrap().args[1..], ["--tone", "formal"]);
    // Whatever it prints is the answer, as it comes.
    let p = make(serde_json::json!({"program": "t.exe", "args": ["${text}"]}), serde_json::json!({"stream": "text", "plain": true}));
    let mut r = Run::new(p, job("x", &[]));
    r.start();
    r.on_http(Head(200));
    assert_eq!(r.on_http(Data("你".into())), Output::Partial("你".into()));
    assert_eq!(r.on_http(Data("好\n".into())), Output::Partial("你好\n".into()));
    assert_eq!(r.on_http(End(Ok(()))), Output::Done("你好".into()));
}

#[test]
fn reports_failures_in_the_services_own_words() {
    let fail = |s: &str| Output::Failed(Fail::Service(s.into()));
    assert_eq!(run("openai", job("hi", &[])).1, Output::Failed(Fail::Setup("apiKey".into())));
    let (mut r, _) = run("openai", job("hi", &[("apiKey", "k"), ("model", "m")]));
    assert_eq!(feed(&mut r, 401, r#"{"error":{"message":"bad key"}}"#), fail("HTTP 401: bad key"));
    let (mut r, _) = run("tencent", job("hi", &[("secret_id", "a"), ("secret_key", "b")]));
    assert_eq!(feed(&mut r, 200, r#"{"Response":{"Error":{"Message":"signature mismatch"}}}"#), fail("signature mismatch"));
    let (mut r, _) = run("yandex", job("hi", &[]));
    assert_eq!(feed(&mut r, 503, "<html>nope</html>"), fail("HTTP 503"));
    let mut j = job("hi", &[("token", "t")]);
    j.to = "fr".into();
    assert_eq!(run("caiyun", j).1, Output::Failed(Fail::Unsupported));
}

#[test]
fn dictionary_layouts() {
    let (mut r, _) = run("google", job("hello", &[("custom_url", "https://mirror.test/")]));
    let out = feed(&mut r, 200, r#"[[["你好","hello",null,null,1],[null,null,"Nǐ hǎo","həˈlō"]],[["interjection",["你好!","喂!"]]],"en"]"#);
    assert_eq!(out, Output::Done("你好\n/həˈlō/\ninterjection  你好!, 喂!".into()));
    let (mut r, _) = run("youdao_dict", job("hello", &[]));
    let ec = r#"{"ec":{"word":[{"usphone":"a","ukphone":"b","trs":[{"tr":[{"l":{"i":["int. 喂"]}}]},{"tr":[{"l":{"i":["n. 招呼"]}}]}]}]}}"#;
    assert_eq!(feed(&mut r, 200, ec), Output::Done("UK /b/   US /a/\nint. 喂\nn. 招呼".into()));
    let (mut r, _) = run("youdao_dict", job("你好", &[]));
    let ce = r##"{"ce":{"word":[{"trs":[{"tr":[{"l":{"i":["",{"#text":"how"}," ",{"#text":"do"}],"#tran":"你好"}}]}]}]}}"##;
    assert_eq!(feed(&mut r, 200, ce), Output::Done("how do  你好".into()));
    let (mut r, _) = run("youdao_dict", job("zzxx", &[]));
    assert_eq!(feed(&mut r, 200, "{}"), Output::Failed(Fail::NotFound));
}

#[test]
fn keyless_services_and_their_fallbacks() {
    // Google's own page wraps JSON in JSON and marks where a space belongs.
    let (mut r, o) = run("google", job("你好。\n\"x\"", &[]));
    let req = send(o);
    assert!(req.url.starts_with("https://translate.google.com/_/TranslateWebserverUi/"), "{}", req.url);
    let body = String::from_utf8(req.body).unwrap();
    let sent = String::from_utf8((0..body.len()).fold((Vec::new(), 0), |(mut v, skip), i| match (skip, body.as_bytes()[i]) {
        (1.., _) => (v, skip - 1),
        (_, b'%') => { v.push(u8::from_str_radix(&body[i + 1..i + 3], 16).unwrap()); (v, 2) }
        (_, c) => { v.push(c); (v, 0) }
    }).0).unwrap();
    let outer: serde_json::Value = serde_json::from_str(sent.strip_prefix("f.req=").unwrap()).unwrap();
    let inner: serde_json::Value = serde_json::from_str(outer[0][0][1].as_str().unwrap()).unwrap();
    assert_eq!(inner, serde_json::json!([["你好。\n\"x\"", "auto", "zh-CN", true], [null]]));
    let inner = serde_json::json!([[], [[[null, null, null, null, null, [["Hello.", null, null], ["Fine.", null, true], ["\nBye", null, null]]]], "en"]]).to_string();
    let answer = format!(")]}}'\n\n{}", serde_json::json!([["wrb.fr", "MkEWBc", inner], ["di", 7]]));
    assert_eq!(feed(&mut r, 200, &answer), Output::Done("Hello. Fine.\nBye".into()));
    // A dropped connection is tried again, then the other address; the first reason is reported.
    let (mut r, o) = run("google", job("hi", &[]));
    let first = send(o);
    assert_eq!(send(r.on_http(End(Err("reset".into())))), first);
    assert!(send(feed(&mut r, 429, "<html>")).url.contains("/translate_a/single?"));
    assert_eq!(feed(&mut r, 500, ""), Output::Failed(Fail::Service("HTTP 429".into())));
    // Microsoft works without a key and switches to Azure with one.
    let (mut r, o) = run("microsoft", job("hi", &[]));
    let req = send(o);
    assert_eq!((req.url.as_str(), &req.body[..]), ("https://edge.microsoft.com/translate/translatetext?from=&to=zh-Hans&isEnterpriseClient=false", &br#"["hi"]"#[..]));
    assert_eq!(feed(&mut r, 200, r#"[{"translations":[{"text":"嗨","to":"zh-Hans"}]}]"#), Output::Done("嗨".into()));
    let (mut r, o) = run("microsoft", job("hi", &[("key", "k")]));
    assert!(send(o).url.starts_with("https://api.cognitive.microsofttranslator.com/"));
    assert!(matches!(feed(&mut r, 401, r#"{"error":{"message":"bad"}}"#), Output::Failed(Fail::Service(e)) if e == "HTTP 401: bad"));
}

#[test]
fn compatible_services_list_their_models() {
    let reg = Registry::bundled();
    let p = std::sync::Arc::new(reg.get("openai").unwrap().models().unwrap());
    let start = |cfg: &[(&str, &str)]| {
        let mut r = Run::new(p.clone(), Job { config: job("", cfg).config, ..Default::default() });
        let o = r.start();
        (r, o)
    };
    assert_eq!(start(&[("url", "https://x.test/v1")]).1, Output::Failed(Fail::Setup("apiKey".into())));
    // A program on this computer needs no key.
    let (_, o) = start(&[("url", "http://localhost:1234/v1/")]);
    let req = send(o);
    assert_eq!((req.url.as_str(), req.method.as_str(), req.headers.len()), ("http://localhost:1234/v1/models", "GET", 0));
    let (mut r, o) = start(&[("url", "https://x.test/v1/chat/completions"), ("apiKey", " k ")]);
    let req = send(o);
    assert_eq!((req.url.as_str(), &req.headers[0]), ("https://x.test/v1/models", &("Authorization".to_string(), "Bearer k".to_string())));
    assert_eq!(feed(&mut r, 200, r#"{"data":[{"id":"a"},{"id":"b"}]}"#), Output::Done("a\nb".into()));
    for v in ocrd_core::registry::vendors("zh") {
        assert!(!v.name.is_empty() && v.url.starts_with("http") && !v.url.ends_with('/'), "{}", v.url);
    }
}

#[test]
fn multi_step_services() {
    let (mut r, o) = run("ocr_baidu", Job { from: "en".into(), image: "AQID".into(), config: job("", &[("client_id", "i"), ("client_secret", "s")]).config, ..Default::default() });
    assert!(send(o).url.contains("client_id=i&client_secret=s"));
    let req = send(feed(&mut r, 200, r#"{"access_token":"tok"}"#));
    assert!(req.url.ends_with("?access_token=tok") && req.body.starts_with(b"language_type=ENG"));
    assert_eq!(feed(&mut r, 200, r#"{"words_result":[{"words":"a"},{"words":"b"}]}"#), Output::Done("a\nb".into()));
    // Eudic: an existing list skips the "create" step.
    let cfg = [("token", "t")];
    let (mut r, o) = run("eudic", job("word", &cfg));
    send(o);
    let req = send(feed(&mut r, 200, r#"{"data":[{"id":"1","name":"x"},{"id":"7","name":"ocrd"}]}"#));
    assert!(req.url.ends_with("/words") && String::from_utf8_lossy(&req.body).contains(r#""id":"7""#));
    let (mut r, o) = run("eudic", job("word", &cfg));
    send(o);
    assert!(send(feed(&mut r, 200, r#"{"data":[]}"#)).url.ends_with("/category"));
    // iFLYTEK wraps its JSON in base64.
    let (mut r, o) = run("ocr_iflytek", Job { config: job("", &[("appid", "a"), ("apikey", "b"), ("apisecret", "c")]).config, ..Default::default() });
    send(o);
    let inner = ocrd_core::text::base64(r#"{"pages":[{"lines":[{"words":[{"content":"你"},{"content":"好"}]},{"words":[{"content":"x"}]},{}]}]}"#.as_bytes());
    assert_eq!(feed(&mut r, 200, &format!(r#"{{"payload":{{"result":{{"text":"{inner}"}}}}}}"#)), Output::Done("你 好\nx".into()));
}

fn session() -> Session {
    let cfg = Config { services: vec![Service::new("yandex", true), Service::new("openai", false), Service::new("youdao_dict", true)], ..Default::default() };
    Session::new(&cfg, &Registry::bundled(), Box::new(|s| s.replace("enc:", "")))
}

#[test]
fn session_runs_cancels_and_ignores_stale_replies() {
    let mut s = session();
    let fx = s.translate("Hello there my friend, how are you?");
    let [Effect::Send(first, req)] = &fx[..] else { panic!("only the open, applicable card runs: {fx:?}") };
    assert!(String::from_utf8_lossy(&req.body).contains("target_lang=zh"));
    assert_eq!((s.detected.as_str(), s.resolved.as_str(), s.visible(2)), ("en", "zh_cn", false));
    let first = *first;
    let fx = s.translate("你好");
    assert!(matches!(&fx[..], [Effect::Cancel(c), Effect::Send(..), Effect::Send(..)] if *c == first));
    assert_eq!(s.resolved, "en");
    assert_eq!(s.on_http(first, End(Ok(()))), (None, vec![]));
    let Effect::Send(id, _) = fx[1] else { unreachable!() };
    s.on_http(id, Head(200));
    s.on_http(id, Data(br#"{"text":["Hello"]}"#.to_vec()));
    assert_eq!(s.on_http(id, End(Ok(()))), (Some(0), vec![Effect::Finished(0)]));
    assert_eq!((s.cards[0].text.as_str(), &s.cards[0].state), ("Hello", &State::Done));
    assert_eq!(s.toggle(1), vec![]);
    assert_eq!(s.cards[1].state, State::Failed(Fail::Setup("apiKey".into())));
    // The other direction starts from the translation.
    assert_eq!((s.swap().as_deref(), s.source.as_str(), s.target.as_str()), (Some("Hello"), "en", "zh_cn"));
    assert_eq!(s.translate("  "), vec![Effect::Cancel(3)]);
}

#[test]
fn target_language_rules() {
    let mut s = session();
    s.target = "zh_cn".into();
    s.translate("你好啊朋友");
    assert_eq!(s.resolved, "en");
    s.target = "zh_tw".into();
    s.translate("你好啊朋友，这个软件");
    assert_eq!(s.resolved, "zh_tw");
    s.target = "auto".into();
    s.translate("bonjour, je ne sais pas où est la gare");
    assert_eq!((s.detected.as_str(), s.resolved.as_str()), ("fr", "zh_cn"));
    s.swap();
    assert_eq!((s.source.as_str(), s.target.as_str()), ("zh_cn", "fr"));
}
