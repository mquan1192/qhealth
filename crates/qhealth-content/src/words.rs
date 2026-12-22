//! Cutting English and Japanese into search words, and the words and phrases
//! of everyday questions in both.

use crate::text::{Syllable, fold};

fn word(s: String) -> Syllable {
    Syllable {
        exact: s.clone(),
        folded: s,
    }
}

// ---------------------------------------------------------------- English

/// Lower case, without accents, plural `s` removed.
pub fn english(s: &str) -> Vec<Syllable> {
    fold(s)
        .replace(['\'', '’'], "")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| word(stem(w)))
        .collect()
}

fn stem(w: &str) -> String {
    // One spelling for words the pages and the questions write differently.
    let one = match w {
        "children" | "childrens" => "child",
        "calories" => "calorie",
        "diarrhoea" => "diarrhea",
        "anaemia" => "anemia",
        "fibre" => "fiber",
        "vaccines" | "vaccination" | "vaccinations" | "vaccinate" | "vaccinated"
        | "immunization" | "immunisation" => "vaccine",
        _ => "",
    };
    if !one.is_empty() {
        return one.to_owned();
    }
    if w.len() > 4 && w.ends_with("ies") {
        return format!("{}y", &w[..w.len() - 3]);
    }
    if w.len() > 4 && w.ends_with("oes") {
        return w[..w.len() - 2].to_owned();
    }
    let keep = w.len() < 4 || ["ss", "us", "is"].iter().any(|e| w.ends_with(e));
    match w.strip_suffix('s') {
        Some(short) if !keep => short.to_owned(),
        _ => w.to_owned(),
    }
}

pub const EN_FILLER: &str = "a an the of in on at for to from with and or is are be am was do does did \
can could should would will may i me my you your we our it its this that these those there what which who \
when where why how much many need needs good best better have has had get got take taking eat eating food \
foods drink drinking use using help helps about if any some more most rich high per day daily every \
each old year month age aged medicine drug pill disease not no too per so as by during while tell give \
their his her he she they them make people person s source contain treat treatment cure";

pub const EN_PHRASES: [(&str, &str); 35] = [
    ("hypertension", "blood pressure"),
    ("clean a wound", "wound"),
    ("high cholesterol", "cholesterol"),
    ("blood sugar", "diabetes blood sugar"),
    ("pregnant", "pregnancy"),
    ("expecting", "pregnancy"),
    ("kid", "child"),
    ("baby", "child"),
    ("infant", "child"),
    ("toddler", "child"),
    ("newborn", "child"),
    ("elderly", "older"),
    ("senior", "older"),
    ("old people", "older"),
    ("jabs", "vaccine"),
    ("jab", "vaccine"),
    ("shot", "vaccine"),
    ("painkiller", "pain"),
    ("pain reliever", "pain"),
    ("tylenol", "paracetamol"),
    ("panadol", "paracetamol"),
    ("acetaminophen", "paracetamol"),
    ("tummy", "stomach"),
    ("stomachache", "stomach"),
    ("belly", "stomach"),
    ("weaning", "complementary foods"),
    ("solids", "complementary foods"),
    ("solid food", "complementary foods"),
    ("weight loss", "overweight"),
    ("lose weight", "overweight"),
    ("fat person", "obesity"),
    ("can t sleep", "insomnia sleep"),
    ("cannot sleep", "insomnia sleep"),
    ("cant sleep", "insomnia sleep"),
    ("check up", "checkup"),
];

pub fn english_age(words: &[Syllable]) -> Option<f32> {
    let w: Vec<&str> = words.iter().map(|w| w.folded.as_str()).collect();
    let baby = w.iter().any(|w| matches!(*w, "old" | "baby" | "child"));
    (0..w.len()).find_map(|i| {
        let n: f32 = w[i].parse().ok()?;
        let next = w.get(i + 1).copied().unwrap_or("");
        let before = i.checked_sub(1).map_or("", |i| w[i]);
        match next {
            "month" if baby && n <= 60.0 => Some(n / 12.0),
            "year" | "yo" | "yr" if n <= 120.0 => Some(n),
            _ if matches!(before, "age" | "aged") && n <= 120.0 => Some(n),
            _ => None,
        }
    })
}

// --------------------------------------------------------------- Japanese

/// Japanese has no spaces. A run of katakana, Latin letters or digits is a
/// word; every kanji and hiragana letter is one of its own, and the pairs of
/// neighbours that the index keeps for every language make words of them.
pub fn japanese(s: &str) -> Vec<Syllable> {
    let mut out: Vec<Syllable> = Vec::new();
    let mut last = Kind::Gap;
    for c in s.chars().map(narrow).flat_map(char::to_lowercase) {
        let kind = kind(c);
        match kind {
            Kind::Gap => {}
            Kind::Letter => out.push(word(c.to_string())),
            _ if kind == last => {
                if let Some(w) = out.last_mut() {
                    w.exact.push(c);
                    w.folded.push(c);
                }
            }
            _ => out.push(word(c.to_string())),
        }
        last = kind;
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Gap,
    Letter,
    Katakana,
    Latin,
    Digit,
}

fn kind(c: char) -> Kind {
    match c {
        '・' => Kind::Gap,
        'ァ'..='ヺ' | 'ー' => Kind::Katakana,
        '0'..='9' => Kind::Digit,
        c if c.is_ascii_alphabetic() => Kind::Latin,
        c if c.is_alphanumeric() => Kind::Letter,
        _ => Kind::Gap,
    }
}

/// Full-width Latin letters and digits as typed by a Japanese keyboard.
fn narrow(c: char) -> char {
    match c {
        '！'..='～' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
        c => c,
    }
}

/// Every letter here is skipped as a single word; its pairs still count.
pub const JA_FILLER: &str = "は が を に の で と も や へ か な い る た て し す ま せ ん う く れ ら り さ \
だ よ ね お ご こ そ あ ど え け つ っ ょ ゃ ゅ ち き み む め ば わ ろ じ ず ぎ ぐ げ べ び ぶ ぼ \
何 食 物 飲 多 少 良 薬 日 1 必 要 量 人 時 方 含 歳 才 代 月 年 的 品 気 高 低 病 効 摂";

pub const JA_PHRASES: [(&str, &str); 40] = [
    ("血圧が高い", "高血圧"),
    ("血圧高め", "高血圧"),
    ("血糖値", "血糖 糖尿病"),
    ("コレステロールが高い", "コレステロール"),
    ("妊婦", "妊娠"),
    ("つわり", "妊娠"),
    ("子供", "子ども"),
    ("こども", "子ども"),
    ("赤ちゃん", "子ども"),
    ("赤ん坊", "子ども"),
    ("小児", "子ども"),
    ("幼児", "子ども"),
    ("お年寄り", "高齢者"),
    ("老人", "高齢者"),
    ("シニア", "高齢者"),
    ("離乳食", "補完食"),
    ("ワクチン", "予防接種 ワクチン"),
    ("注射", "予防接種"),
    ("健診", "健康診断"),
    ("検診", "検査"),
    ("眠れない", "不眠 睡眠"),
    ("寝れない", "不眠 睡眠"),
    ("寝不足", "睡眠"),
    ("頭が痛い", "頭痛"),
    ("お腹が痛い", "腹痛"),
    ("胃が痛い", "胃痛 胃"),
    ("胃もたれ", "胃"),
    ("発熱", "熱"),
    ("結果", "効果"),
    ("熱さまし", "解熱"),
    ("熱冷まし", "解熱"),
    ("痛み止め", "鎮痛"),
    ("アセトアミノフェン", "パラセタモール"),
    ("タンパク質", "たんぱく質"),
    ("蛋白質", "たんぱく質"),
    ("プロテイン", "たんぱく質"),
    ("サプリ", "サプリメント"),
    ("ダイエット", "過体重 肥満"),
    ("太りすぎ", "過体重 肥満"),
    ("花粉症", "アレルギー性鼻炎"),
];

/// "40歳", "40代", "6か月", "生後6ヶ月".
pub fn japanese_age(words: &[Syllable]) -> Option<f32> {
    let w: Vec<&str> = words.iter().map(|w| w.folded.as_str()).collect();
    (0..w.len()).find_map(|i| {
        let n: f32 = w[i].parse().ok()?;
        match w.get(i + 1).copied().unwrap_or("") {
            "歳" | "才" | "代" if n <= 120.0 => Some(n),
            "か" | "ヶ" | "ヵ" | "カ" | "ケ" | "箇" if w.get(i + 2) == Some(&"月") && n <= 60.0 => {
                Some(n / 12.0)
            }
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(w: &[Syllable]) -> String {
        let v: Vec<&str> = w.iter().map(|w| w.folded.as_str()).collect();
        v.join("|")
    }

    #[test]
    fn cuts_words() {
        assert_eq!(
            show(&english("Children's berries, 2 eggs")),
            "child|berry|2|egg"
        );
        assert_eq!(
            show(&japanese("ビタミンＣの多い食品")),
            "ビタミン|c|の|多|い|食|品"
        );
        assert_eq!(show(&japanese("40歳・検査")), "40|歳|検|査");
    }

    #[test]
    fn ages() {
        let en = |s: &str| english_age(&english(s));
        assert_eq!(en("checkup at 40 years old"), Some(40.0));
        assert_eq!(en("6 month old baby"), Some(0.5));
        assert_eq!(en("age 50"), Some(50.0));
        assert_eq!(en("vitamin b12 2 tablets"), None);
        let ja = |s: &str| japanese_age(&japanese(s));
        assert_eq!(ja("40歳の健康診断"), Some(40.0));
        assert_eq!(ja("生後6か月"), Some(0.5));
        assert_eq!(ja("6ヶ月の赤ちゃん"), Some(0.5));
        assert_eq!(ja("1日30分"), None);
    }
}
