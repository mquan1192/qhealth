//! Questions that cannot wait: a search for "dấu hiệu đột quỵ" must lead to
//! 115 and first aid, whatever the ranking of the pages says.

use crate::i18n::Lang;
use crate::text::{self, Syllable};
use crate::words;

/// The page that holds every topic.
pub const PAGE: &str = "/huong-dan/khan-cap";

/// The numbers to call, the medical one first. Both work while 113, 114 and 115
/// are joined into 113; the sources are on the emergency page. The one place to
/// change when 115 closes, with `content/guides/khan-cap.md`.
pub const NUMBERS: [&str; 2] = ["115", "113"];

/// The numbers inside a sentence: "115 hoặc 113".
pub fn numbers() -> String {
    NUMBERS.join(" hoặc ")
}

/// A part of the emergency page.
#[derive(Debug, PartialEq, Eq)]
pub struct Topic {
    /// Its anchor on [`PAGE`]; empty: the top of the page.
    pub anchor: &'static str,
    /// Vietnamese, as in `ui.toml`.
    pub name: &'static str,
    /// Words of a question, separated by commas: Vietnamese, English, Japanese.
    says: [&'static str; 3],
}

/// The parts of the page, in its order.
pub static TOPICS: [Topic; 11] = [
    Topic {
        anchor: "dot-quy",
        name: "Đột quỵ",
        says: [
            "đột quỵ, đột quị, tai biến, tê nửa người, tai biến mạch máu não, nhồi máu não, xuất huyết não, méo miệng, méo mặt, liệt nửa người",
            "stroke, face drooping, face droop, slurred speech",
            "脳卒中, 脳梗塞, 脳出血, くも膜下出血, ろれつ",
        ],
    },
    Topic {
        anchor: "dau-nguc",
        name: "Đau ngực",
        says: [
            "đau ngực, đau thắt ngực, tức ngực, nhồi máu, nhồi máu cơ tim, đau tim",
            "heart attack, chest pain, chest tightness, tight chest",
            "心筋梗塞, 狭心症, 胸の痛み, 胸が痛い, 胸痛, 心臓発作",
        ],
    },
    Topic {
        anchor: "ngung-tho",
        name: "Bất tỉnh, ngừng thở",
        says: [
            "bất tỉnh, xỉu, tim ngừng đập, ngất, ngất xỉu, hôn mê, ngừng thở, ngưng thở, ngừng tim, ngưng tim, không thở, ép tim, hô hấp nhân tạo, hà hơi thổi ngạt, cpr",
            "unconscious, unresponsive, collapsed, isnt breathing, passed out, fainted, fainting, not breathing, stopped breathing, cardiac arrest, cpr, chest compression",
            "意識がない, 意識不明, 倒れた, 呼吸していない, 失神, 呼吸をしていない, 息をしていない, 呼吸停止, 心停止, 心肺蘇生, 心臓マッサージ, 胸骨圧迫",
        ],
    },
    Topic {
        anchor: "hoc",
        name: "Hóc dị vật",
        says: [
            "hóc, bị nghẹn, mắc nghẹn, bị sặc, hóc dị vật, hóc xương, bị hóc, dị vật đường thở, sặc sữa, sặc cháo, nghẹt thở, heimlich",
            "choking, choke, choked, heimlich, object in throat",
            "窒息, 息ができない, 餅が詰, のどに詰, 喉に詰, のどにつま, 喉につま, 誤嚥",
        ],
    },
    Topic {
        anchor: "co-giat",
        name: "Co giật",
        says: [
            "co giật, động kinh, sốt cao co giật, làm kinh",
            "seizure, convulsion, epileptic, febrile seizure",
            "けいれん, 痙攣, ひきつけ, てんかん",
        ],
    },
    Topic {
        anchor: "phan-ve",
        name: "Phản vệ (dị ứng nặng)",
        says: [
            "phản vệ, sốc phản vệ, dị ứng nặng, sốc thuốc",
            "anaphylaxis, anaphylactic, severe allergic, severe allergy",
            "アナフィラキシー",
        ],
    },
    Topic {
        anchor: "bong",
        name: "Bỏng",
        says: [
            "bỏng, phỏng, bị bỏng, bị phỏng, giật điện, bỏng nước sôi, phỏng nước sôi, bỏng lửa, bỏng bô, bỏng dầu, sơ cứu bỏng, sơ cứu phỏng, điện giật",
            "burn, burned, burnt, scald, scalded, electric shock, electrocuted",
            "やけど, 火傷, 熱傷, 感電",
        ],
    },
    Topic {
        anchor: "ngo-doc",
        name: "Ngộ độc",
        says: [
            "ngộ độc, trúng độc, uống nhầm, quá liều, ngạt khí, khí than, thuốc trừ sâu, thuốc chuột",
            "poison, poisoning, poisoned, overdose, overdosed, swallowed bleach, carbon monoxide",
            "中毒, 誤飲, 過量服薬, 一酸化炭素",
        ],
    },
    Topic {
        anchor: "chay-mau",
        name: "Chảy máu nhiều",
        says: [
            "chảy máu nhiều, chảy nhiều máu, chảy máu không cầm, không cầm được máu, cầm máu, mất máu, đứt tay sâu",
            "heavy bleeding, severe bleeding, bleeding heavily, stop bleeding, bleeding wont stop",
            "大量出血, 出血が止まらない, 血が止まらない, 止血",
        ],
    },
    Topic {
        anchor: "duoi-nuoc",
        name: "Đuối nước",
        says: [
            "đuối nước, ngạt nước, chết đuối",
            "drowning, drowned",
            "溺水, 溺れ, おぼれ",
        ],
    },
    Topic {
        anchor: "tu-hai",
        name: "Khi có ý nghĩ tự hại",
        says: [
            "tự tử, tự sát, tự hại, muốn chết, không muốn sống",
            "suicide, suicidal, kill myself, want to die, self harm, end my life",
            "自殺, 死にたい, 自傷, 消えたい",
        ],
    },
];

/// An emergency without a part of its own, or only the word for one.
static ANY: Topic = Topic {
    anchor: "",
    name: "Khẩn cấp và sơ cứu",
    says: [
        "cấp cứu, sơ cứu, khẩn cấp, xe cứu thương, gọi 115, số 115, gọi 113, số 113, khó thở, rắn cắn, say nắng, sốc nhiệt",
        "emergency, first aid, ambulance, call 115, trouble breathing, difficulty breathing, shortness of breath, cant breathe, snake bite, heat stroke, heatstroke",
        "救急, 応急, 緊急, 115に電話, 呼吸困難, 息が苦しい, 息苦しい, 蛇にかまれ, 熱中症",
    ],
};

/// Phrases that hold a word of a topic above and mean something else.
const OTHER: [&str; 3] = [
    "bỏng ngô, bỏng gạo, bong gân, bỏng rạ, phỏng rạ, phỏng vấn, hóc môn, ngất ngây, tai biến sản khoa, tránh thai khẩn cấp",
    "heat stroke, heart burn, emergency contraception, emergency contraceptive, emergency contraceptives, first aid kit, burn fat, burn calories, fat burn, burned calories, calories burned",
    "アルコール中毒, スマホ中毒, カフェイン中毒, ゲーム中毒, 足がけいれん, 足のけいれん, まぶたのけいれん, 緊急避妊, 緊急避妊薬",
];

impl Topic {
    /// Where to send the reader, without the language.
    pub fn path(&self) -> String {
        if self.anchor.is_empty() {
            PAGE.to_owned()
        } else {
            format!("{PAGE}#{}", self.anchor)
        }
    }
}

/// The emergency a question is about, if any. The longest phrase wins; a
/// general word ("sơ cứu") gives way to a named emergency.
pub fn find(query: &str, lang: Lang) -> Option<&'static Topic> {
    let (n, cut): (usize, fn(&str) -> Vec<Syllable>) = match lang {
        Lang::Vi => (0, text::syllables),
        Lang::En => (1, words::english),
        Lang::Ja => (2, words::japanese),
    };
    if NUMBERS.contains(&query.trim()) {
        return Some(&ANY);
    }
    let q = cut(query);
    let accented = q.iter().any(Syllable::accented);
    // How many words of the question the best phrase of a list covers.
    let covers = |list: &str| {
        list.split(',')
            .map(&cut)
            .filter(|p| !p.is_empty() && holds(&q, p, accented, lang))
            .map(|p| p.len())
            .max()
            .unwrap_or(0)
    };
    let other = covers(OTHER[n]);
    let mut best: Option<(usize, &'static Topic)> = None;
    for t in &TOPICS {
        let c = covers(t.says[n]);
        if c > other.max(best.map_or(0, |b| b.0)) {
            best = Some((c, t));
        }
    }
    let any = covers(ANY.says[n]);
    match best {
        Some((_, t)) => Some(t),
        None if any > 0 && any >= other => Some(&ANY),
        None => None,
    }
}

fn holds(q: &[Syllable], phrase: &[Syllable], accented: bool, lang: Lang) -> bool {
    // One short word without its marks says too little: "hoc" is "học"
    // (learn) before it is "hóc" (choke).
    if lang == Lang::Vi && phrase.len() == 1 && !accented && phrase[0].accented() {
        return false;
    }
    q.windows(phrase.len()).any(|w| {
        w.iter().zip(phrase).all(|(a, b)| {
            if accented {
                a.exact == b.exact
            } else {
                a.folded == b.folded
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor(q: &str, lang: Lang) -> Option<&'static str> {
        find(q, lang).map(|t| t.anchor)
    }

    #[test]
    fn urgent_questions_are_seen() {
        for (q, want) in [
            ("dấu hiệu đột quỵ", "dot-quy"),
            ("dau hieu dot quy", "dot-quy"),
            ("bị tai biến phải làm sao", "dot-quy"),
            ("đau ngực trái", "dau-nguc"),
            ("nhồi máu cơ tim", "dau-nguc"),
            ("trẻ bị hóc xương cá", "hoc"),
            ("hoc di vat", "hoc"),
            ("sốt cao co giật", "co-giat"),
            ("sơ cứu bỏng", "bong"),
            ("so cuu bong", "bong"),
            ("bé bị bỏng nước sôi", "bong"),
            ("ngộ độc thực phẩm", "ngo-doc"),
            ("sốc phản vệ", "phan-ve"),
            ("cách cầm máu", "chay-mau"),
            ("sơ cứu đuối nước", "duoi-nuoc"),
            ("số điện thoại cấp cứu", ""),
            ("khó thở", ""),
            ("115", ""),
            (" 113 ", ""),
            ("gọi 113", ""),
            ("so 113", ""),
            ("dấu hiệu nhồi máu", "dau-nguc"),
            ("bé bị nghẹn", "hoc"),
            ("trẻ bị sặc", "hoc"),
            ("bị giật điện", "bong"),
            ("bi bong", "bong"),
            ("quá liều paracetamol", "ngo-doc"),
            ("uống thuốc quá liều", "ngo-doc"),
            ("tim ngừng đập", "ngung-tho"),
            ("tê nửa người", "dot-quy"),
            ("muốn chết", "tu-hai"),
        ] {
            assert_eq!(anchor(q, Lang::Vi), Some(want), "{q}");
        }
        for (q, want) in [
            ("signs of a stroke", "dot-quy"),
            ("heat stroke", ""),
            ("chest pain", "dau-nguc"),
            ("baby choking", "hoc"),
            ("burns first aid", "bong"),
            ("how to do CPR", "ngung-tho"),
            ("he isn't breathing", "ngung-tho"),
            ("overdosed on pills", "ngo-doc"),
            ("I want to die", "tu-hai"),
        ] {
            assert_eq!(anchor(q, Lang::En), Some(want), "{q}");
        }
        for (q, want) in [
            ("脳卒中のサイン", "dot-quy"),
            ("やけどの応急処置", "bong"),
            ("胸が痛い", "dau-nguc"),
            ("喉に詰まった", "hoc"),
            ("救急車の番号", ""),
            ("息ができない", "hoc"),
            ("喉に餅が詰まった", "hoc"),
            ("子供の熱性けいれん", "co-giat"),
        ] {
            assert_eq!(anchor(q, Lang::Ja), Some(want), "{q}");
        }
    }

    #[test]
    fn everyday_questions_are_left_alone() {
        for q in [
            "bong gân",
            "bong gan",
            "bỏng ngô bao nhiêu calo",
            "bông cải xanh",
            "hoc sinh nên ăn gì",
            "hóa học",
            "chảy máu chân răng thiếu chất gì",
            "sốt xuất huyết",
            "thiếu máu",
            "đau đầu uống thuốc gì",
            "nhiễm độc gan",
            "hóc môn tăng trưởng",
            "bỏng rạ",
            "bi bong gan",
            "phỏng vấn",
            "thuốc tránh thai khẩn cấp",
            "huyết áp 115/75",
            "113 kcal",
            "tai biến sản khoa",
            "",
        ] {
            assert_eq!(anchor(q, Lang::Vi), None, "{q}");
        }
        for q in [
            "heartburn",
            "heart burn",
            "foods that burn fat",
            "calories burned walking",
            "emergency contraception",
            "first aid kit",
            "blood pressure 115/75",
        ] {
            assert_eq!(anchor(q, Lang::En), None, "{q}");
        }
        for q in ["カフェイン中毒", "足がけいれんする", "緊急避妊", "血圧115"]
        {
            assert_eq!(anchor(q, Lang::Ja), None, "{q}");
        }
    }
}
