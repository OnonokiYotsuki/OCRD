//! Request signatures compared with the ones the original Pot code produces for the same input.
use ocrd_core::{provider::{Job, Output, Run}, registry::Registry, text};

const TEXT: &str = "Hello, world! It's a (test)*\n测试";
const WANT: &[(&str, &str)] = &[
    ("tencent", "TC3-HMAC-SHA256 Credential=AKID/2025-12-24/tmt/tc3_request, SignedHeaders=content-type;host, Signature=b3c3db292531f0928d3d666bc4f87bfb4d534120284d5e0a686d3a5302287a52"),
    ("volcengine", "HMAC-SHA256 Credential=AKID/20251224/cn-north-1/translate/request, SignedHeaders=content-type;host;x-content-sha256;x-date, Signature=f5468157bd02e9c7e750a1477baacb81a0e6cca36a18b7370712e4ecff663293"),
    ("alibaba", "heeBcbXi1T3%2FRDXAIxoUg383cyg%3D"),
    ("youdao", "20537d159bef6a12521127b4c197cc8cea332730bddf04aca2648e7445f33da2"),
    ("baidu", "ea60f78c00f8fb3fc6fb1125879ae876"),
    ("baidu_field", "bd7b60ffb50446c4c211b7f8fa85f347"),
    ("chatglm", "eyJhbGciOiJIUzI1NiIsInNpZ25fdHlwZSI6IlNJR04ifQ.eyJhcGlfa2V5IjoiQUtJRCIsImV4cCI6MTc2NjYwMDA2MDAwMCwidGltZXN0YW1wIjoxNzY2NjAwMDAwMDAwfQ._CmiYYqXJqwFniRf-4Zz5SFmG92CeN1_2yTYx3qi1f0"),
    ("ocr_tencent", "TC3-HMAC-SHA256 Credential=AKID/2025-12-24/ocr/tc3_request, SignedHeaders=content-type;host, Signature=2847cba895820044acd7f2d7890d7a824a4ae53b2d729e92268ab4a978c5d536"),
    ("ocr_tencent_accurate", "TC3-HMAC-SHA256 Credential=AKID/2025-12-24/ocr/tc3_request, SignedHeaders=content-type;host, Signature=7adf48eb8b77396bb7b75054858234d430784bfef72b6e04448e613812be660c"),
    ("ocr_volcengine", "HMAC-SHA256 Credential=AKID/20251224/cn-north-1/cv/request, SignedHeaders=content-type;host;x-content-sha256;x-date, Signature=e1bee54eb1323417a7bc531555ba7e80b4256fbf8ba1bd3d944230c76aa7d2d5"),
    ("ocr_volcengine_multi", "HMAC-SHA256 Credential=AKID/20251224/cn-north-1/cv/request, SignedHeaders=content-type;host;x-content-sha256;x-date, Signature=0fe748e7e83295aed41c88ff0e283a2803cb9bb4a06279b3a3f082c614f274a8"),
    ("ocr_iflytek", "YXBpX2tleT0iQUtJRCIsIGFsZ29yaXRobT0iaG1hYy1zaGEyNTYiLCBoZWFkZXJzPSJob3N0IGRhdGUgcmVxdWVzdC1saW5lIiwgc2lnbmF0dXJlPSJrU2x6RmNTd29rVmhOWmFDU3ZNUUNzRHNranY1a3ZLbHhPZjFhZ1I4RW5zPSI="),
    ("ocr_iflytek_intsig", "YXBpX2tleT0iQUtJRCIsIGFsZ29yaXRobT0iaG1hYy1zaGEyNTYiLCBoZWFkZXJzPSJob3N0IGRhdGUgcmVxdWVzdC1saW5lIiwgc2lnbmF0dXJlPSI3UXZIcDVPbXhsVXhNRUhMTnFEQnlSSzNQMUVpYWlUVktzemkwYVJ2LzNNPSI="),
    ("ocr_iflytek_latex", "api_key=\"AKID\", algorithm=\"hmac-sha256\", headers=\"host date request-line digest\", signature=\"lEXGCubUDiBOmSG+YknpV84HMOPm6s3Q4bgtXpPHcWE=\""),
    ("ocr_baidu_img", "035a012435488c5c5cdfdae3b0a46c2b"),
];

#[test]
fn match_the_original_implementation() {
    let r = Registry::bundled();
    let mut bad = Vec::new();
    for (id, want) in WANT {
        text::freeze(Some(1_766_600_000_000));
        let p = r.get(id).unwrap();
        let mut config: std::collections::HashMap<String, String> = [
            ("secret_id", "AKID"), ("secret_key", "SKEY"), ("accesskey_id", "AKID"), ("accesskey_secret", "SKEY"), ("appkey", "AKID"),
            ("key", "SKEY"), ("secret", "SKEY"), ("apikey", "AKID"), ("apisecret", "SKEY"), ("apiKey", "AKID.SKEY"),
        ].map(|(k, v)| (k.to_string(), v.to_string())).into();
        config.insert("appid".into(), if id.contains("iflytek") { "APP" } else { "AKID" }.into());
        let to = if p.kind == ocrd_core::registry::Kind::Translate { "zh_cn" } else { "" };
        let job = Job { text: TEXT.into(), from: "auto".into(), to: to.into(), image: "AQID".into(), config, ..Default::default() };
        let Output::Send(req) = Run::new(p.clone(), job).start() else { panic!("{id} did not send") };
        let mut seen = req.url.clone() + "\n" + &String::from_utf8_lossy(&req.body);
        for (k, v) in &req.headers {
            seen += &format!("\n{k}: {v}");
        }
        if !seen.contains(want) && !seen.contains(&text::url_encode(want.as_bytes())) {
            bad.push(format!("{id}\n  want {want}\n  sent {}", seen.chars().take(1500).collect::<String>()));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n\n"));
}
