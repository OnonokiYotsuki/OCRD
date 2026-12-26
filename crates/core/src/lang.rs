//! Language table and an offline detector based on scripts, function words and diacritics.
use serde_json::Value;

pub struct Lang {
    pub code: &'static str,
    /// BCP-47 tag, for fonts, OCR and speech.
    pub tag: &'static str,
    pub en: &'static str,
    pub zh: &'static str,
}
const fn l(code: &'static str, tag: &'static str, en: &'static str, zh: &'static str) -> Lang {
    Lang { code, tag, en, zh }
}
pub const LANGS: &[Lang] = &[
    l("zh_cn", "zh-CN", "Simplified Chinese", "简体中文"),
    l("zh_tw", "zh-TW", "Traditional Chinese", "繁体中文"),
    l("en", "en-US", "English", "英语"),
    l("ja", "ja-JP", "Japanese", "日语"),
    l("ko", "ko-KR", "Korean", "韩语"),
    l("fr", "fr-FR", "French", "法语"),
    l("es", "es-ES", "Spanish", "西班牙语"),
    l("de", "de-DE", "German", "德语"),
    l("ru", "ru-RU", "Russian", "俄语"),
    l("it", "it-IT", "Italian", "意大利语"),
    l("pt_pt", "pt-PT", "Portuguese", "葡萄牙语"),
    l("pt_br", "pt-BR", "Brazilian Portuguese", "巴西葡萄牙语"),
    l("tr", "tr-TR", "Turkish", "土耳其语"),
    l("vi", "vi-VN", "Vietnamese", "越南语"),
    l("id", "id-ID", "Indonesian", "印尼语"),
    l("th", "th-TH", "Thai", "泰语"),
    l("ms", "ms-MY", "Malay", "马来语"),
    l("ar", "ar-SA", "Arabic", "阿拉伯语"),
    l("fa", "fa-IR", "Persian", "波斯语"),
    l("he", "he-IL", "Hebrew", "希伯来语"),
    l("hi", "hi-IN", "Hindi", "印地语"),
    l("uk", "uk-UA", "Ukrainian", "乌克兰语"),
    l("pl", "pl-PL", "Polish", "波兰语"),
    l("nl", "nl-NL", "Dutch", "荷兰语"),
    l("sv", "sv-SE", "Swedish", "瑞典语"),
    l("nb_no", "nb-NO", "Norwegian Bokmål", "书面挪威语"),
    l("nn_no", "nn-NO", "Norwegian Nynorsk", "新挪威语"),
    l("km", "km-KH", "Khmer", "高棉语"),
    l("mn_cy", "mn-MN", "Mongolian (Cyrillic)", "蒙古语（西里尔）"),
    l("mn_mo", "mn-Mong-CN", "Mongolian", "蒙古语"),
    l("yue", "zh-HK", "Cantonese", "粤语"),
];

pub fn find(code: &str) -> Option<&'static Lang> {
    LANGS.iter().find(|l| l.code == code)
}
pub fn name(code: &str, ui: &str) -> &'static str {
    find(code).map_or("", |l| if ui.starts_with("zh") { l.zh } else { l.en })
}
pub fn tag(code: &str) -> &'static str {
    find(code).map_or("en-US", |l| l.tag)
}
/// Same language regardless of script or region ("zh_cn" and "zh_tw").
pub fn same_family(a: &str, b: &str) -> bool {
    let f = |c: &str| if c == "yue" { "zh".to_string() } else { c.split('_').next().unwrap_or(c).to_string() };
    f(a) == f(b)
}

/// Expands a manifest's language map. `"@names"` gives English names (for LLM prompts),
/// `"@iso"` two-letter codes; other keys override single entries and `null` removes one.
pub fn provider_languages(v: &Value) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = match v["base"].as_str().or(v.as_str()) {
        Some("@names") => std::iter::once(("auto".into(), "auto-detected language".into())).chain(LANGS.iter().map(|l| (l.code.into(), l.en.into()))).collect(),
        Some("@iso") => std::iter::once(("auto".into(), "auto".into()))
            .chain(LANGS.iter().filter(|l| !["mn_mo", "yue"].contains(&l.code)).map(|l| (l.code.into(), l.code.split('_').next().unwrap_or_default().into())))
            .collect(),
        _ => vec![],
    };
    for (k, v) in v.as_object().into_iter().flatten().filter(|(k, _)| *k != "base") {
        out.retain(|(c, _)| c != k);
        if let Some(s) = v.as_str() {
            out.push((k.clone(), s.into()));
        }
    }
    out
}

const TRADITIONAL: &str = "們個這來時說國學會為對發經過還進點開關長門問間東車馬魚鳥龍見貝頁風飛電話語讀書寫聽買賣員圖動務場實現應該讓認識請謝難題機關係統與將後樣種類數據軟體網絡資訊檔案處理應當嗎麼";
const SIMPLIFIED: &str = "们个这来时说国学会为对发经过还进点开关长门问间东车马鱼鸟龙见贝页风飞电话语读书写听买卖员图动务场实现应该让认识请谢难题机关系统与将后样种类数据软体网络资讯档案处理应当吗么";

const WORDS: &[(&str, &str, &str)] = &[
    ("en", "the of and to in is that it for was with as on are this be by not you have from or at which an we can will has they but all their if would your more one about our what there when do i no hello how why my me his her its he she thank please", ""),
    ("fr", "le la les des et est un une du en que qui dans pour pas sur au avec ce il je vous nous sont plus par ne se elle mais ou où très être cette bonjour merci", "çœêèùû"),
    ("es", "el la los las de que y en un una es por con para no se del al lo como más pero su sus está son muy este esta hola gracias cómo qué", "ñ¿¡"),
    ("de", "der die das und ist ein eine nicht mit den von zu auf für im dem des sich auch es ich sie wir aber oder wie wird sind war haben bei nach einen hallo danke", "ßäöü"),
    ("it", "il lo la gli di che è e un una per non con del della sono si nel alla come più anche ma questo questa ciao grazie sei", "ìò"),
    ("pt_pt", "o a os as de que e em um uma do da não para com por é se no na mais como mas dos das está são você isso olá obrigado muito", "ãõ"),
    ("nl", "de het een en van is dat niet op te zijn met voor aan er maar ook als dit bij naar je ik wij hij zij wordt hallo", ""),
    ("sv", "och att det är som en på för av med den till inte har ett om men var jag vi du han hon från hej tack", "å"),
    ("nb_no", "og det er som en på for av med den til ikke har et om men var jeg vi du han hun fra hei takk å", "æø"),
    ("pl", "i w na z do nie się jest że to jak ale o od po za co dla są być czy tak ten ta dziękuję cześć", "ąęłńśźż"),
    ("tr", "ve bir bu da de için ile ne çok mi ama gibi daha var olarak ben sen o biz merhaba değil", "ğşı"),
    ("vi", "và là của có không cho một các được trong với này người tôi bạn những đã để khi", "ăđơưạảấầẩậắằẵặẹẻẽếềểễệỉịọỏốồổỗộớờởỡợụủứừửữựỳỵỷỹ"),
    ("id", "yang dan di dengan untuk dari ini itu tidak pada adalah ke akan juga dalam saya anda bisa ada karena sudah halo terima kasih", ""),
];

/// Returns a core language code; falls back to English for text without evidence.
pub fn detect(text: &str) -> &'static str {
    let (mut han, mut kana, mut hangul, mut cyr, mut arab, mut words) = (0, 0, 0, 0, 0, 0);
    let mut in_word = false;
    for c in text.chars().take(4000) {
        let latin = c.is_alphabetic() && (c as u32) < 0x2B0 || (0x1E00..0x1F00).contains(&(c as u32));
        if latin && !in_word {
            words += 1;
        }
        in_word = latin || (in_word && c == '\'');
        match c as u32 {
            0x3040..=0x30FF => kana += 1,
            0xAC00..=0xD7AF | 0x1100..=0x11FF => hangul += 1,
            0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x20000..=0x3FFFF => han += 1,
            0x0400..=0x04FF => cyr += 1,
            0x0600..=0x06FF | 0xFB50..=0xFDFF => arab += 1,
            0x0590..=0x05FF => return "he",
            0x0E00..=0x0E7F => return "th",
            0x0900..=0x097F => return "hi",
            0x1780..=0x17FF => return "km",
            0x1800..=0x18AF => return "mn_mo",
            _ => {}
        }
    }
    let has = |set: &str| text.chars().any(|c| set.contains(c));
    let count = |set: &str| text.chars().filter(|c| set.contains(*c)).count();
    // A Latin word carries roughly as much meaning as two ideographs.
    let foreign = han + kana + hangul + cyr + arab;
    if foreign * 3 >= words * 4 && foreign > 0 {
        return if kana > 0 && kana * 8 >= han {
            "ja"
        } else if hangul >= han.max(1) {
            "ko"
        } else if han > 0 && han >= cyr && han >= arab {
            if count(TRADITIONAL) > count(SIMPLIFIED) { "zh_tw" } else { "zh_cn" }
        } else if arab >= cyr {
            if has("پچژگ") { "fa" } else { "ar" }
        } else if has("іїєґІЇЄҐ") {
            "uk"
        } else if has("өүӨҮ") {
            "mn_cy"
        } else {
            "ru"
        };
    }
    let lower = text.chars().take(2000).collect::<String>().to_lowercase();
    let tokens: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).filter(|t| !t.is_empty()).take(200).collect();
    let mut best = ("en", 0usize);
    for (code, common, marks) in WORDS {
        let hits = tokens.iter().filter(|t| common.split(' ').any(|w| w == **t)).count() * 2;
        let marks = lower.chars().filter(|c| marks.contains(*c)).take(30).count() * 2;
        if hits + marks > best.1 {
            best = (code, hits + marks);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects() {
        for (t, want) in [
            ("The quick brown fox jumps over the lazy dog.", "en"),
            ("hello", "en"),
            ("ubiquitous", "en"),
            ("今天天气很好", "zh_cn"),
            ("這個軟體的設計讓人覺得很舒服", "zh_tw"),
            ("请使用 Visual Studio Code 打开", "zh_cn"),
            ("The word 你好 means hello in Chinese", "en"),
            ("お元気ですか。日本語の文章です", "ja"),
            ("안녕하세요 반갑습니다", "ko"),
            ("Привет, как дела?", "ru"),
            ("Привіт, як справи? Її ім'я", "uk"),
            ("Je ne sais pas où est la bibliothèque", "fr"),
            ("¿Dónde está la biblioteca?", "es"),
            ("Ich weiß nicht, wo die Bibliothek ist", "de"),
            ("Non so dove sia la biblioteca, ma è vicino", "it"),
            ("Eu não sei onde está a biblioteca", "pt_pt"),
            ("Tôi không biết thư viện ở đâu", "vi"),
            ("Kütüphanenin nerede olduğunu bilmiyorum ama çok yakın", "tr"),
            ("Nie wiem, gdzie jest biblioteka", "pl"),
            ("Saya tidak tahu di mana perpustakaan itu", "id"),
            ("مرحبا كيف حالك", "ar"),
            ("سلام، چطوری؟", "fa"),
            ("สวัสดีครับ", "th"),
            ("123 + 456", "en"),
        ] {
            assert_eq!(detect(t), want, "{t}");
        }
    }

    #[test]
    fn language_maps() {
        let m = provider_languages(&serde_json::json!({"base": "@iso", "zh_cn": "zh-CN", "th": null}));
        let get = |k: &str| m.iter().find(|(c, _)| c == k).map(|(_, v)| v.as_str());
        assert_eq!((get("zh_cn"), get("pt_br"), get("th"), get("auto")), (Some("zh-CN"), Some("pt"), None, Some("auto")));
        assert!(same_family("zh_cn", "zh_tw") && !same_family("en", "ja"));
    }
}
