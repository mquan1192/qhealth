//! Body mass index for adults, on the scale of Bộ Y tế for Asian adults
//! (Quyết định 2892/QĐ-BYT, Bảng 4.1) and its waist rule (Mục 4.2).
//! The page computes on the server so it works without JavaScript; the
//! script repeats the same arithmetic in the browser from the bands this
//! module writes into the page, so there is one table of thresholds.

/// One band of the adult scale. `from` is inclusive, on the BMI rounded to
/// one decimal (the table is written 18,5–22,9 / 23–24,9).
#[derive(Debug)]
pub struct Band {
    pub key: &'static str,
    pub label: &'static str,
    pub from: f64,
    pub advice: &'static str,
}

/// [`BANDS`] for the page script, in the language of `lib`.
pub fn bands(lib: &qhealth_content::Library) -> Vec<serde_json::Value> {
    BANDS
        .iter()
        .map(|b| {
            serde_json::json!({
                "key": b.key, "from": b.from, "label": lib.t(b.label), "advice": lib.t(b.advice),
            })
        })
        .collect()
}

pub const BANDS: [Band; 5] = [
    Band {
        key: "thieu-can",
        label: "Thiếu cân",
        from: 0.0,
        advice: "Thấp hơn khoảng bình thường. Nếu sụt cân không rõ lý do hoặc ăn kém kéo dài, hãy đi khám.",
    },
    Band {
        key: "binh-thuong",
        label: "Bình thường",
        from: 18.5,
        advice: "Trong khoảng bình thường cho người châu Á (18,5–22,9).",
    },
    Band {
        key: "thua-can",
        label: "Thừa cân",
        from: 23.0,
        advice: "Từ BMI 23, nếu có thêm yếu tố nguy cơ, Bộ Y tế khuyên xét nghiệm tiểu đường.",
    },
    Band {
        key: "beo-phi-1",
        label: "Béo phì độ I",
        from: 25.0,
        advice: "Bộ Y tế xếp vào béo phì. Nên gặp bác sĩ để kiểm tra đường huyết, huyết áp, mỡ máu và được tư vấn.",
    },
    Band {
        key: "beo-phi-2",
        label: "Béo phì độ II",
        from: 30.0,
        advice: "Bộ Y tế xếp vào béo phì độ II. Nên gặp bác sĩ để được đánh giá và điều trị.",
    },
];

/// Waist at or above which Bộ Y tế calls it abdominal obesity, in cm.
pub const WAIST_MEN: f64 = 90.0;
pub const WAIST_WOMEN: f64 = 80.0;

/// Accepted input ranges; anything outside is a typing mistake.
pub const HEIGHT_CM: (f64, f64) = (100.0, 230.0);
pub const WEIGHT_KG: (f64, f64) = (25.0, 300.0);
pub const WAIST_CM: (f64, f64) = (40.0, 200.0);

/// The scale drawn on the page covers BMI 15 to 35.
pub const SCALE: (f64, f64) = (15.0, 35.0);

/// A number typed the Vietnamese way ("1,65", "68") or with a dot.
pub fn parse(s: &str) -> Option<f64> {
    let t = s.trim().replace(',', ".");
    if t.is_empty() || t.len() > 8 || !t.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn within(v: f64, (lo, hi): (f64, f64)) -> bool {
    (lo..=hi).contains(&v)
}

/// BMI rounded to one decimal, or a message for the reader.
pub fn bmi(height_cm: f64, weight_kg: f64) -> Result<f64, &'static str> {
    if !within(height_cm, HEIGHT_CM) {
        return Err("Chiều cao cần trong khoảng 100–230 cm.");
    }
    if !within(weight_kg, WEIGHT_KG) {
        return Err("Cân nặng cần trong khoảng 25–300 kg.");
    }
    let m = height_cm / 100.0;
    Ok((weight_kg / (m * m) * 10.0).round() / 10.0)
}

pub fn band(bmi: f64) -> &'static Band {
    BANDS
        .iter()
        .rev()
        .find(|b| bmi >= b.from)
        .unwrap_or(&BANDS[0])
}

/// Where the marker sits on the drawn scale, 0–100.
pub fn position(bmi: f64) -> f64 {
    let (lo, hi) = SCALE;
    ((bmi.clamp(lo, hi) - lo) / (hi - lo) * 1000.0).round() / 10.0
}

/// The waist limit for "nam" or "nu".
pub fn waist_limit(sex: &str) -> Option<f64> {
    match sex {
        "nam" => Some(WAIST_MEN),
        "nu" => Some(WAIST_WOMEN),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_follow_the_table() {
        assert_eq!(band(18.4).key, "thieu-can");
        assert_eq!(band(18.5).key, "binh-thuong");
        assert_eq!(band(22.9).key, "binh-thuong");
        assert_eq!(band(23.0).key, "thua-can");
        assert_eq!(band(24.9).key, "thua-can");
        assert_eq!(band(25.0).key, "beo-phi-1");
        assert_eq!(band(29.9).key, "beo-phi-1");
        assert_eq!(band(30.0).key, "beo-phi-2");
    }

    #[test]
    fn computes_and_rounds() {
        // 68 / 1.65² = 24.977… → 25.0, which is obesity grade I on this scale.
        assert_eq!(bmi(165.0, 68.0), Ok(25.0));
        assert_eq!(band(bmi(165.0, 68.0).unwrap()).key, "beo-phi-1");
        assert_eq!(bmi(170.0, 60.0), Ok(20.8));
        assert!(bmi(1.65, 68.0).is_err(), "metres are refused, not misread");
        assert!(bmi(165.0, 0.0).is_err());
    }

    #[test]
    fn parses_comma_and_dot() {
        assert_eq!(parse("1,5"), Some(1.5));
        assert_eq!(parse(" 68 "), Some(68.0));
        assert_eq!(parse("abc"), None);
        assert_eq!(parse("NaN"), None);
        assert_eq!(parse("1e2"), None, "same rule as the page script");
        assert_eq!(parse("-60"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn marker_is_clamped() {
        assert_eq!(position(10.0), 0.0);
        assert_eq!(position(25.0), 50.0);
        assert_eq!(position(50.0), 100.0);
    }
}
