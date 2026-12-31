//! What the recipe list filters by. Every trait is computed from the
//! ingredients, so nobody has to tag a recipe by hand.

use crate::fit::{Condition, Fit, State, Topic};
use crate::model::{Food, FoodGroup, Recipe};
use crate::text::{self, Syllable};
use crate::{DishFacts, Library, search};

/// What a dish is mostly made of. A dish can have several.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Main {
    Pork,
    Beef,
    Chicken,
    /// Duck, and the few dishes of quail, turkey or lamb.
    OtherMeat,
    Fish,
    Seafood,
    Egg,
    Bean,
    Vegetable,
}

impl Main {
    pub const ALL: [Self; 9] = [
        Self::Pork,
        Self::Beef,
        Self::Chicken,
        Self::OtherMeat,
        Self::Fish,
        Self::Seafood,
        Self::Egg,
        Self::Bean,
        Self::Vegetable,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Pork => "Heo",
            Self::Beef => "Bò",
            Self::Chicken => "Gà",
            Self::OtherMeat => "Vịt, thịt khác",
            Self::Fish => "Cá",
            Self::Seafood => "Tôm, mực",
            Self::Egg => "Trứng",
            Self::Bean => "Đậu, đậu hũ",
            Self::Vegetable => "Rau, nấm",
        }
    }

    /// In the address: `/nau-an?chinh=bo,ga`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Pork => "heo",
            Self::Beef => "bo",
            Self::Chicken => "ga",
            Self::OtherMeat => "vit",
            Self::Fish => "ca",
            Self::Seafood => "tom-muc",
            Self::Egg => "trung",
            Self::Bean => "dau",
            Self::Vegetable => "rau",
        }
    }

    /// `None` for foods that never name a dish: seasoning, oil, starch.
    /// A test checks that every meat and every fish has a kind.
    pub fn of(f: &Food) -> Option<Self> {
        Some(match f.group {
            FoodGroup::Meat => match f.slug.as_str() {
                "thit-bo" | "thit-bo-xay" => Self::Beef,
                "thit-ga" | "dui-ga" | "canh-ga" | "ga-mai-gia" | "gan-ga" | "chan-ga" => {
                    Self::Chicken
                }
                "thit-vit" | "chim-cut" | "ga-tay" | "thit-cuu" => Self::OtherMeat,
                "thit-lon-nac" | "thit-ba-chi" | "thit-vai-lon" | "suon-lon" | "suon-lon-chin"
                | "thit-lon-xay" | "chan-gio" | "gan-lon" | "pate-gan" | "thit-nguoi" => Self::Pork,
                _ => return None,
            },
            FoodGroup::Fish => match f.slug.as_str() {
                "tom" | "tom-chien-bot" | "muc" | "cua" | "ngao" | "thanh-cua" | "trung-ca"
                | "vem" | "so-diep" => Self::Seafood,
                s if s.starts_with("ca-") || s == "cha-ca" => Self::Fish,
                _ => return None,
            },
            FoodGroup::Egg => Self::Egg,
            FoodGroup::Legume => Self::Bean,
            FoodGroup::Vegetable => Self::Vegetable,
            _ => return None,
        })
    }

    /// The share of the solid weight from which it counts. Nearly every dish
    /// has some onion, so vegetables need much more.
    fn enough(self) -> f64 {
        match self {
            Self::Vegetable => 0.35,
            _ => 0.10,
        }
    }
}

/// Made from animals although they are no meat or fish by group.
const ANIMAL: [&str; 6] = [
    "nuoc-mam",
    "dau-hao",
    "mo-lon",
    "bot-nem-ga",
    "nuoc-dung-bo",
    "nuoc-dung-nhat",
];

/// What the list knows of one recipe.
#[derive(Debug, Clone)]
pub struct Traits {
    /// One portion, not rounded.
    pub facts: DishFacts,
    pub main: Vec<Main>,
    /// No meat, fish or sauce made from them; eggs and milk may be there.
    pub meatless: bool,
    /// One for each condition; `None` for dips, pickles, doughs and fillings,
    /// which are not eaten alone.
    pub fits: Option<Vec<Fit>>,
}

impl Traits {
    pub fn fit(&self, c: Condition) -> Option<&Fit> {
        self.fits.as_ref()?.iter().find(|f| f.condition == c)
    }

    /// Whether a dish is known to stay within a limit that holds for
    /// everybody (for saturated fat the one of 10 %).
    pub fn within(&self, topic: Topic) -> bool {
        self.fit(Condition::Pressure).is_some_and(|f| {
            f.checks
                .iter()
                .any(|c| c.topic == topic && c.state == State::Within)
        })
    }
}

/// Filters that a search text asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    LowSalt,
    LowEnergy,
    HighProtein,
    Meatless,
    For(Condition),
}

/// Longer phrases first: "cao huyết áp" before "huyết áp".
const WISHES: [(&str, Wish); 28] = [
    ("ít muối", Wish::LowSalt),
    ("ít mặn", Wish::LowSalt),
    ("ăn nhạt", Wish::LowSalt),
    ("ít calo", Wish::LowEnergy),
    ("ít kcal", Wish::LowEnergy),
    ("ít năng lượng", Wish::LowEnergy),
    ("nhiều đạm", Wish::HighProtein),
    ("giàu đạm", Wish::HighProtein),
    ("nhiều protein", Wish::HighProtein),
    ("giàu protein", Wish::HighProtein),
    ("món chay", Wish::Meatless),
    ("ăn chay", Wish::Meatless),
    ("chay", Wish::Meatless),
    ("bệnh tiểu đường", Wish::For(Condition::Diabetes)),
    ("tiểu đường", Wish::For(Condition::Diabetes)),
    ("đái tháo đường", Wish::For(Condition::Diabetes)),
    ("huyết áp cao", Wish::For(Condition::Pressure)),
    ("cao huyết áp", Wish::For(Condition::Pressure)),
    ("tăng huyết áp", Wish::For(Condition::Pressure)),
    ("huyết áp", Wish::For(Condition::Pressure)),
    ("mỡ máu cao", Wish::For(Condition::Lipids)),
    ("mỡ máu", Wish::For(Condition::Lipids)),
    ("máu nhiễm mỡ", Wish::For(Condition::Lipids)),
    ("bệnh gút", Wish::For(Condition::Gout)),
    ("gút", Wish::For(Condition::Gout)),
    ("bệnh gout", Wish::For(Condition::Gout)),
    ("gout", Wish::For(Condition::Gout)),
    ("bệnh gut", Wish::For(Condition::Gout)),
];

/// What stands before the name of an illness, longest first: "cho người bị
/// tiểu đường".
const BEFORE: [&str; 9] = [
    "cho người bị bệnh",
    "cho người bị",
    "cho người bệnh",
    "cho người",
    "người bị",
    "bị bệnh",
    "cho",
    "bệnh",
    "và",
];
/// Dropped only when nothing else is left before the illness: "món" may be
/// "khoai môn" typed without accents, "người" "thịt nguội", "bị" "bí".
const ALONE: [&str; 7] = ["món ăn", "món hợp", "món", "ăn", "người", "bị", "hợp"];
/// What stands after it.
const AFTER: [&str; 4] = ["nên ăn gì", "ăn được gì", "ăn gì", "nên ăn"];

fn same(words: &[&str], phrase: &str, accented: bool) -> bool {
    let want = text::syllables(phrase);
    words.len() == want.len()
        && words.iter().zip(&want).all(|(w, f)| {
            matches!(&text::syllables(w)[..], [one]
                if if accented { one.exact == f.exact } else { one.folded == f.folded })
        })
}

/// Drops the words around an illness that was at `at`. Without this, "món
/// cho người gút" would look for "món cho người".
fn drop_around(words: &mut Vec<&str>, at: usize, accented: bool) {
    let len = |p: &str| p.split(' ').count();
    if let Some(p) = AFTER
        .iter()
        .find(|p| at + len(p) <= words.len() && same(&words[at..at + len(p)], p, accented))
    {
        words.drain(at..at + len(p));
    }
    let mut end = at;
    if let Some(p) = BEFORE
        .iter()
        .find(|p| len(p) <= end && same(&words[end - len(p)..end], p, accented))
    {
        words.drain(end - len(p)..end);
        end -= len(p);
    }
    if ALONE.iter().any(|p| same(&words[..end], p, accented)) {
        words.drain(..end);
    }
}

/// Takes the wishes out of a search text: "canh ít muối" is "canh" with the
/// low-salt filter on. The rest keeps the visitor's spelling.
pub fn wishes(query: &str) -> (String, Vec<Wish>) {
    let mut words: Vec<&str> = query.split_whitespace().collect();
    let accented = text::syllables(query).iter().any(Syllable::accented);
    let mut found = Vec::new();
    for (phrase, wish) in WISHES {
        let want = text::syllables(phrase);
        let at = words.windows(want.len()).position(|part| {
            part.iter().zip(&want).all(|(w, f)| {
                matches!(&text::syllables(w)[..], [one]
                    if if accented { one.exact == f.exact } else { one.folded == f.folded })
            })
        });
        if let Some(at) = at {
            words.drain(at..at + want.len());
            if matches!(wish, Wish::For(_)) {
                drop_around(&mut words, at, accented);
            }
            if !found.contains(&wish) {
                found.push(wish);
            }
        }
    }
    (words.join(" "), found)
}

impl Library {
    /// What the list knows of recipe number `i` of [`Library::recipes`].
    pub fn traits(&self, i: usize) -> &Traits {
        &self.recipe_traits[i]
    }

    /// Recipe numbers for a text, best first.
    pub fn search_recipes(&self, query: &str) -> Vec<usize> {
        self.recipe_index.search(query, usize::MAX, false)
    }

    pub(crate) fn build_cook(&mut self) {
        self.recipe_traits = self.recipes.iter().map(|r| self.traits_of(r)).collect();
        let pages: Vec<search::Page> = self
            .recipes
            .iter()
            .map(|r| {
                let mut p = self.recipe_page(r);
                // Here "trứng cút" may lead to a dish: the food's own page is
                // not in this list. Seasoning would only add noise.
                for i in r.items() {
                    let food = self.food(&i.food);
                    if food.is_some_and(|f| !matches!(f.group, FoodGroup::Other | FoodGroup::Fat)) {
                        p.body = format!("{} {}", p.body, i.name);
                    }
                }
                p
            })
            .collect();
        self.recipe_index = search::Index::build(&pages, self.lang);
    }

    fn traits_of(&self, r: &Recipe) -> Traits {
        let mut whole = 0.0;
        let mut by_kind = [0.0; Main::ALL.len()];
        let mut meatless = true;
        for i in r.items() {
            let Some(f) = self.food(&i.food) else {
                continue;
            };
            let animal = matches!(f.group, FoodGroup::Meat | FoodGroup::Fish)
                || ANIMAL.contains(&f.slug.as_str());
            meatless &= i.meatless || !animal;
            // Liquids would hide what the dish is made of.
            if f.group == FoodGroup::Drink || f.slug == "nuoc-cot-dua" {
                continue;
            }
            let g = i.g.unwrap_or(0.0);
            whole += g;
            if let Some(m) = Main::of(f) {
                by_kind[m as usize] += g;
            }
        }
        Traits {
            facts: self.recipe_facts(r),
            main: Main::ALL
                .into_iter()
                .filter(|&m| by_kind[m as usize] > 0.0 && by_kind[m as usize] >= whole * m.enough())
                .collect(),
            meatless,
            fits: self.fits_of(r),
        }
    }
}

/// The kinds inside the large group "Bánh, chè": the key in the address and
/// the tag that puts a dish in it. A dish may have two ("bông lan hấp").
pub const CAKE_KINDS: [(&str, &str); 13] = [
    ("hap", "Bánh hấp, luộc"),
    ("mi", "Bánh mì"),
    ("kem", "Bánh kem, bông lan"),
    ("nuong", "Bánh nướng"),
    ("chien", "Bánh chiên"),
    ("la-nep", "Bánh lá, bánh nếp"),
    ("trung-thu", "Bánh trung thu, bánh dẻo"),
    ("quy-keo", "Bánh quy, kẹo"),
    ("che", "Chè"),
    ("rau-cau", "Rau câu, flan, kem"),
    ("pizza", "Pizza, ăn vặt"),
    ("do-uong", "Đồ uống, sữa"),
    ("vo-nhan", "Vỏ, nhân, sốt"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_meat_and_fish_has_a_kind() {
        for f in &Library::load().unwrap().foods {
            if matches!(f.group, FoodGroup::Meat | FoodGroup::Fish) {
                assert!(Main::of(f).is_some(), "{} has no kind", f.slug);
            }
        }
    }

    #[test]
    fn traits_follow_the_ingredients() {
        let lib = Library::load().unwrap();
        let of = |slug: &str| lib.traits(lib.recipes.iter().position(|r| r.slug == slug).unwrap());
        assert!(of("sup-nam-chay").meatless);
        // Called meatless by the video, but it has oyster sauce.
        assert!(!of("mien-xao-nam").meatless);
        assert!(!of("kim-chi-tuoi").meatless);
        assert_eq!(of("com-chien-tom").main, [Main::Seafood, Main::Egg]);
        assert_eq!(of("thit-vien-kho-trung-cut").main, [Main::Pork, Main::Egg]);
        assert_eq!(of("bo-luc-lac").main, [Main::Beef]);
    }

    #[test]
    fn wishes_leave_the_words() {
        let w = |q: &str| wishes(q);
        assert_eq!(w("canh ít muối"), ("canh".into(), vec![Wish::LowSalt]));
        assert_eq!(w("canh it muoi"), ("canh".into(), vec![Wish::LowSalt]));
        assert_eq!(w("món chay"), (String::new(), vec![Wish::Meatless]));
        assert_eq!(w("Gà nhiều đạm"), ("Gà".into(), vec![Wish::HighProtein]));
        // Burnt is not meatless.
        assert_eq!(w("cơm cháy"), ("cơm cháy".into(), vec![]));
        assert_eq!(w(""), (String::new(), vec![]));
        let sugar = vec![Wish::For(Condition::Diabetes)];
        assert_eq!(
            w("món cho người tiểu đường"),
            (String::new(), sugar.clone())
        );
        for (query, rest) in [
            ("canh cho nguoi tieu duong", "canh"),
            ("tiểu đường nên ăn gì", ""),
            ("người bị bệnh tiểu đường", ""),
            // Words of the dish stay.
            ("canh bi dao tieu duong", "canh bi dao"),
            ("khoai mon cho nguoi tieu duong", "khoai mon"),
            ("bi do tieu duong", "bi do"),
            ("thit nguoi tieu duong", "thit nguoi"),
            ("đồ ăn sáng tiểu đường", "đồ ăn sáng"),
        ] {
            assert_eq!(w(query), (rest.into(), sugar.clone()), "{query}");
        }
        let two = vec![Wish::For(Condition::Diabetes), Wish::For(Condition::Gout)];
        assert_eq!(w("món cho người gút và tiểu đường"), (String::new(), two));
        let both = vec![Wish::For(Condition::Pressure), Wish::For(Condition::Gout)];
        assert_eq!(w("cá cao huyết áp gout"), ("cá".into(), both));
    }
}
