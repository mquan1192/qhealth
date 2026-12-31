//! Which recipes stay within the limits that guidelines give for people with
//! diabetes, high blood pressure, high blood lipids or gout.
//!
//! Computed from the ingredients, never tagged by hand. A dish passes only
//! when every check is known to pass: a figure our food table lacks, an
//! ingredient that is not counted, or an estimate close to a limit makes the
//! check [`State::Unsure`]. The limits and their sources are on the guide
//! `loc-mon-theo-benh`; a test compares the two.

use crate::model::{Food, FoodGroup, Recipe, RecipeGroup};
use crate::text;
use crate::{Library, SALT_PER_SODIUM};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Diabetes,
    Pressure,
    Lipids,
    Gout,
}

impl Condition {
    pub const ALL: [Self; 4] = [Self::Diabetes, Self::Pressure, Self::Lipids, Self::Gout];

    pub fn label(self) -> &'static str {
        match self {
            Self::Diabetes => "Tiểu đường",
            Self::Pressure => "Huyết áp cao",
            Self::Lipids => "Mỡ máu cao",
            Self::Gout => "Gút",
        }
    }

    /// In the address: `/nau-an?benh=gut`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Diabetes => "tieu-duong",
            Self::Pressure => "huyet-ap",
            Self::Lipids => "mo-mau",
            Self::Gout => "gut",
        }
    }

    /// The guide on what to eat with it.
    pub fn guide(self) -> &'static str {
        match self {
            Self::Diabetes => "tieu-duong-nen-an-gi",
            Self::Pressure => "tang-huyet-ap-nen-an-gi",
            Self::Lipids => "mo-mau-nen-an-gi",
            Self::Gout => "gut-nen-an-gi",
        }
    }

    /// The limits the condition is about: a dish over one of these is never
    /// [`Level::Near`].
    pub fn main(self) -> &'static [Topic] {
        match self {
            Self::Diabetes => &[Topic::Carb, Topic::FreeSugar, Topic::Fried, Topic::Cake],
            Self::Pressure => &[Topic::Salt, Topic::Fried],
            Self::Lipids => &[Topic::SatFat, Topic::Cholesterol, Topic::Fried],
            Self::Gout => &[Topic::Avoid, Topic::PurineFoods, Topic::Fried],
        }
    }
}

/// The guide that explains the limits.
pub const GUIDE: &str = "loc-mon-theo-benh";

/// Free sugars and saturated fat, percent of the dish's energy: "less than".
pub const FREE_SUGAR: f64 = 10.0;
pub const SAT_FAT: f64 = 10.0;
/// Saturated fat with high blood lipids.
pub const SAT_FAT_LIPIDS: f64 = 7.0;
/// Carbohydrate with diabetes, percent of energy: "at most".
pub const CARB: f64 = 60.0;
/// Grams of salt in a portion, "at most": a fifth of the 5 g of a day for
/// one dish of a meal, three tenths when the dish is the whole meal.
pub const SALT_DISH: f64 = 1.0;
pub const SALT_MEAL: f64 = 1.5;
/// A third of the 200 mg of a day.
pub const CHOLESTEROL: f64 = 67.0;
/// A third of the 150 g of meat, fish and pulses of a day.
pub const PURINE_FOODS: f64 = 50.0;
/// Dried pulses and tofu skin weigh up to this much more once soaked, and
/// the limit is about what is eaten.
const SOAKED: f64 = 2.5;
/// Amounts we estimated ourselves may be off by this much and the dish must
/// still pass.
const MARGIN: f64 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Within,
    Over,
    Unsure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    /// Grams in a portion.
    Salt,
    /// Percent of energy, as are the next two.
    SatFat,
    FreeSugar,
    Carb,
    /// Milligrams in a portion.
    Cholesterol,
    /// Grams of meat, fish and pulses in a portion.
    PurineFoods,
    /// Offal, meat stock, shellfish or alcohol; `names` says which.
    Avoid,
    /// Fried in oil.
    Fried,
    /// Bread, cakes, sweet soups: to be limited with diabetes, whatever
    /// share of the energy their oil leaves to carbohydrate.
    Cake,
    /// Mushrooms and asparagus, on which the sources disagree.
    Disputed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub topic: Topic,
    pub state: State,
    /// As printed.
    pub value: f64,
    pub limit: f64,
    /// The ingredients behind an `Over` of [`Topic::Avoid`], or those that
    /// leave the check `Unsure`.
    pub names: Vec<String>,
}

impl Check {
    /// How far over the limit: 1.5 is half too much. The kinds of food to
    /// avoid have no amount.
    pub fn excess(&self) -> f64 {
        match (self.state, self.limit > 0.0) {
            (State::Over, true) => self.value / self.limit,
            (State::Over, false) => f64::INFINITY,
            _ => 1.0,
        }
    }
}

/// Where a dish stands for one condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Every check is within.
    Within,
    /// The checks of [`Condition::main`] are within, and what is over is so
    /// by no more than [`NEAR`] times its limit.
    Near,
    Over,
    /// Nothing decides against it, but something is not known.
    Unsure,
}

/// See [`Level::Near`].
pub const NEAR: f64 = 2.0;

#[derive(Debug, Clone)]
pub struct Fit {
    pub condition: Condition,
    pub level: Level,
    pub checks: Vec<Check>,
}

impl Fit {
    pub fn over(&self) -> impl Iterator<Item = &Check> {
        self.checks.iter().filter(|c| c.state == State::Over)
    }

    /// The list of dishes for a condition shows these.
    pub fn listed(&self) -> bool {
        self.level <= Level::Near
    }

    /// 1 when within, then the more the further over.
    pub fn excess(&self) -> f64 {
        self.checks.iter().map(Check::excess).fold(1.0, f64::max)
    }
}

/// Total sugars of these count as free sugars, besides everything in the
/// groups [`FoodGroup::Other`] and [`FoodGroup::Drink`]. The milk sugar of
/// condensed milk is counted too: rather too much than too little.
const SWEETENED: [&str; 8] = [
    "banh-quy-graham",
    "banh-sampa",
    "sua-dac",
    "sua-dau-nanh",
    "nuoc-cam",
    "nuoc-cot-chanh",
    "mut-trai-cay",
    "nam-viet-quat-kho",
];

const OFFAL_STOCK_SHELLFISH: [&str; 12] = [
    "gan-ga",
    "gan-lon",
    "pate-gan",
    "nuoc-dung-bo",
    "nuoc-dung-nhat",
    "tom",
    "tom-chien-bot",
    "cua",
    "ngao",
    "vem",
    "so-diep",
    "trung-ca",
];

/// Pulses as sold, dry.
const DRY: [&str; 6] = [
    "dau-xanh",
    "dau-nanh",
    "dau-den",
    "dau-do",
    "dau-trang",
    "dau-phu-kho",
];

/// Ingredients that the recipes count as a milder food, because the table
/// has none of their own: the foods, and the words in the ingredient's name.
/// Their salt is not known; of the sausages, not the fat and sugar either.
const STAND_INS: [(&[&str], &[&str]); 3] = [
    (&["long-do-trung", "trung-ga", "trung-vit"], &["muối"]),
    (&["bo"], &["mặn", "muối"]),
    (
        &["thit-nguoi", "thit-lon-xay", "thit-vai-lon", "thit-ba-chi"],
        &["lạp", "sống", "xíu", "muối"],
    ),
];

/// Ingredients without figures. Only these are known to matter for one thing
/// alone; [`plain`] ones for nothing; any other for everything.
const ONLY_SALT: [&str; 9] = [
    "cà chua khô",
    "bột ngọt",
    "bột nổi",
    "bột nở",
    "muối",
    "nước muối",
    "nước soda",
    "nước tro tàu",
    "bột tro",
];
const ONLY_SUGAR: [&str; 4] = ["đường", "nước trái cây", "nước màu", "nước đường"];

/// Water, herbs, spices, colours, setting agents, things not eaten.
const PLAIN: &[&str] = &[
    "nước",
    "đá",
    "tiêu",
    "vani",
    "tinh chất",
    "hương",
    "men",
    "lá",
    "gelatin",
    "bột gelatin",
    "ớt",
    "hành",
    "sả",
    "cây sả",
    "gừng",
    "tỏi",
    "nghệ",
    "bột nghệ",
    "bột quế",
    "bột tỏi",
    "bột hành",
    "bột gừng",
    "bột vani",
    "bột ớt chuông",
    "bột thảo quả",
    "bột ngò",
    "bột nhục đậu khấu",
    "bột thì là",
    "bột tiêu",
    "bột húng lìu",
    "bột địa liền",
    "bột sa khương",
    "bột sa cương",
    "bột rau câu",
    "rau câu",
    "bột khai",
    "bột trà xanh",
    "bột lá",
    "bột ngũ vị",
    "ngũ vị hương",
    "bột sương sáo",
    "cream of tartar",
    "hoa",
    "quế",
    "màu",
    "bột màu",
    "rễ ngò",
    "đầu hành",
    "củ hành",
    "rau",
    "xà lách",
    "ngò",
    "húng",
    "tía tô",
    "kinh giới",
    "diếp cá",
    "thì là",
    "mùi tây",
    "hẹ",
    "bông hẹ",
    "riềng",
    "thảo quả",
    "đinh hương",
    "tiểu hồi",
    "hạt ngò",
    "hạt điều màu",
    "chanh",
    "tắc",
    "vỏ chanh",
    "vỏ cam",
    "giấm",
    "cần",
    "dưa leo",
    "giá",
    "boa rô",
    "que",
    "dây",
    "giấy",
    "vôi",
    "hương thảo",
    "oregano",
    "cỏ xạ hương",
    "ngải bún",
    "nhụy hoa",
];

/// Any of these words takes an ingredient out of the plain ones: "nước hầm",
/// "nước cốt dừa", "hành phi".
const LOADED: &[&str] = &[
    "hầm",
    "lèo",
    "dùng",
    "súp",
    "dashi",
    "ninh",
    "kho",
    "mắm",
    "tương",
    "muối",
    "soda",
    "tro",
    "xương",
    "thịt",
    "gà",
    "vịt",
    "bò",
    "heo",
    "tôm",
    "cá",
    "mực",
    "dừa",
    "đường",
    "siro",
    "sữa",
    "đậu",
    "nếp",
    "sên",
    "tế",
    "phi",
    "mỡ",
    "dầu",
    "bơ",
    "trái",
    "ép",
    "bắp",
    "cơm",
    "mè",
    "thắng",
    "rim",
    "om",
    "xào",
    "xíu",
    "mọc",
    "nấm",
    "bưởi",
    "sen",
    "khoai",
    "lót",
    "cognac",
];

/// Water that something was soaked or blanched in, and is poured away or only
/// carries starch. The words of [`LOADED`] do not count here.
const POURED: &[&str] = &[
    "nước ngâm",
    "nước trụng",
    "nước chần",
    "nước trần",
    "nước rửa",
    "nước rang",
    "nước hấp",
    "nước nấu",
    "nước luộc trứng",
    "nước hoa bưởi",
    "nước lá dứa",
];

fn starts(words: &[String], phrase: &str) -> bool {
    let want = exact(phrase);
    words.len() >= want.len() && words[..want.len()] == want[..]
}

fn exact(s: &str) -> Vec<String> {
    text::syllables(s).into_iter().map(|w| w.exact).collect()
}

/// Flavours, whatever they taste of, and vegetables that lend a stock their
/// taste and are thrown away.
const ALWAYS_PLAIN: &[&str] = &[
    "tinh chất",
    "hương",
    "bột rau câu",
    "rau câu",
    "diếp cá",
    "dấp cá",
    "nấm",
    "cà rốt",
    "củ cải trắng",
    "su su",
    "cà chua",
];

/// Mushrooms count as plain here; [`Topic::Disputed`] looks at them.
fn plain(name: &str) -> bool {
    name.split([',', '(', '/']).all(|part| {
        let words = exact(part);
        let is = |list: &[&str]| list.iter().any(|p| starts(&words, p));
        words.is_empty()
            || (is(POURED) && !meaty(&words))
            || (is(ALWAYS_PLAIN) && !is(&ONLY_SALT))
            || is(&["tùy", "tùy chọn"])
            || (is(PLAIN)
                && !is(&ONLY_SUGAR)
                && !LOADED
                    .iter()
                    .any(|l| exact(l).iter().all(|l| words.contains(l))))
    })
}

fn meaty(words: &[String]) -> bool {
    [
        "gà", "thịt", "heo", "vịt", "bò", "mọc", "xương", "tôm", "cá",
    ]
    .iter()
    .any(|m| words.contains(&exact(m)[0]))
}

/// Bones and the water of boiled meat: meat stock, by name.
fn stock(name: &str) -> bool {
    let words = exact(name);
    let is = |list: &[&str]| list.iter().any(|p| starts(&words, p));
    is(&[
        "xương",
        "viên súp",
        "nước súp",
        "nước hầm",
        "nước ninh",
        "nước lèo",
    ]) || (is(&["nước luộc", "nước nấu", "nước hấp", "nước om"]) && meaty(&words))
}

/// Uncounted ingredients that are shellfish or alcohol, dried ones included.
/// Alcohol for rinsing and soaking is left to the unknown.
fn shellfish_or_alcohol(name: &str) -> bool {
    let words = exact(name);
    let is = |list: &[&str]| list.iter().any(|p| starts(&words, p));
    let rinse = ["rửa", "ngâm", "trần", "luộc", "khử"];
    is(&[
        "tôm",
        "tép",
        "vỏ tôm",
        "đầu và vỏ tôm",
        "nước luộc tôm",
        "sò",
        "sá sùng",
    ]) || (is(&["rượu"]) && !rinse.iter().any(|w| words.contains(&exact(w)[0])))
}

/// The water something was boiled in, when the name does not say what.
fn some_water(name: &str) -> bool {
    let words = exact(name);
    words == exact("nước luộc") || words == exact("nước nấu") || words == exact("nước hấp và nước")
}

/// See [`STAND_INS`]; the second is whether fat and sugar are unknown too.
fn stand_in(name: &str, food: &str) -> Option<bool> {
    let words = exact(name);
    STAND_INS
        .iter()
        .position(|(foods, names)| {
            foods.contains(&food) && names.iter().any(|n| words.contains(&exact(n)[0]))
        })
        .map(|at| at == 2)
}

fn fried(r: &Recipe) -> bool {
    let name = exact(&r.name);
    let has = |phrase: &str| {
        let want = exact(phrase);
        name.windows(want.len()).any(|w| w == want)
    };
    r.tags.iter().any(|t| t == "Chiên" || t == "Bánh chiên")
        || has("quẩy")
        || has("rán")
        // The air fryer, the onions on top and fried rice are something else.
        || (has("chiên") && !["nồi chiên", "hành chiên", "cơm chiên"].iter().any(|p| has(p)))
}

/// One nutrient of one portion: as printed elsewhere, and at the most it can
/// be when what we do not know is as bad as possible.
#[derive(Default)]
struct Sum {
    value: f64,
    most: f64,
}

impl Library {
    /// `None` for what nobody eats alone: dips, pickles, doughs, fillings,
    /// and noodles without anything on them.
    pub(crate) fn fits_of(&self, r: &Recipe) -> Option<Vec<Fit>> {
        if r.group == RecipeGroup::Condiment
            || r.tags.iter().any(|t| t == "Vỏ, nhân, sốt" || t == "Sơ chế")
            || r.slug.starts_with("vo-")
        {
            return None;
        }
        let only_noodles = r.items().all(|i| {
            self.food(&i.food).is_none_or(|f| {
                matches!(
                    f.group,
                    FoodGroup::Grain
                        | FoodGroup::Tuber
                        | FoodGroup::Egg
                        | FoodGroup::Fat
                        | FoodGroup::Other
                        | FoodGroup::Drink
                )
            })
        });
        if r.group == RecipeGroup::Noodle && only_noodles {
            return None;
        }
        let checks = Checks::new(self, r);
        Some(Condition::ALL.map(|c| checks.fit(c)).to_vec())
    }
}

struct Checks {
    salt: Check,
    sat_fat: Check,
    sat_fat_lipids: Check,
    free_sugar: Check,
    carb: Check,
    cholesterol: Check,
    fried: Check,
    cake: Check,
    purine: Vec<Check>,
}

impl Checks {
    fn new(lib: &Library, r: &Recipe) -> Self {
        let portions = f64::from(r.servings);
        // `most` stands in where the table has no figure.
        let sum = |of: &dyn Fn(&Food) -> (f64, f64)| {
            let mut s = Sum::default();
            for i in r.items() {
                let (Some(f), Some(g)) = (lib.food(&i.food), i.g) else {
                    continue;
                };
                let (value, most) = of(f);
                let most = most * g / 100.0 / portions * if i.assumed { MARGIN } else { 1.0 };
                s.value += value * g / 100.0 / portions;
                s.most += most;
            }
            s
        };
        let get = |f: &Food, n: &str| f.per_100g.get(n).copied();
        let or = |v: Option<f64>, most: f64| (v.unwrap_or(0.0), v.unwrap_or(most));
        let energy = sum(&|f| or(get(f, "nang-luong"), 0.0)).value.max(1.0);
        let stand_ins = |all: bool| -> Vec<String> {
            r.items()
                .filter(|i| stand_in(&i.name, &i.food).is_some_and(|sausage| all || sausage))
                .map(|i| i.name.clone())
                .collect()
        };
        let uncounted = |loose: &[&str], not: &[&str], also: Vec<String>| -> Vec<String> {
            let mut names: Vec<String> = r
                .items()
                .filter(|i| lib.food(&i.food).is_none() && !plain(&i.name))
                .filter(|i| {
                    let words = exact(&i.name);
                    let is = |list: &[&str]| list.iter().any(|p| starts(&words, p));
                    is(loose) || !is(not)
                })
                .map(|i| i.name.clone())
                .chain(also)
                .collect();
            names.sort_unstable();
            names.dedup();
            names
        };
        let for_salt = uncounted(&ONLY_SALT, &ONLY_SUGAR, stand_ins(true));
        let for_sugar = uncounted(&ONLY_SUGAR, &ONLY_SALT, stand_ins(false));
        let for_fat = uncounted(
            &[],
            &[&ONLY_SALT[..], &ONLY_SUGAR[..]].concat(),
            stand_ins(false),
        );

        // `below`: the limit itself is already too much.
        let check = |topic, s: Sum, digits: i32, limit: f64, below: bool, names: &[String]| {
            let round = |v: f64| (v * 10f64.powi(digits)).round() / 10f64.powi(digits);
            let ok = |v: f64| {
                if below {
                    round(v) < limit
                } else {
                    round(v) <= limit
                }
            };
            let state = if !ok(s.value) {
                State::Over
            } else if !names.is_empty() || !ok(s.most) {
                State::Unsure
            } else {
                State::Within
            };
            Check {
                topic,
                state,
                value: round(s.value),
                limit,
                names: if state == State::Unsure {
                    names.to_vec()
                } else {
                    Vec::new()
                },
            }
        };
        // Grams in 100 g where the table is silent. Glutamate has salt only.
        let unknown = |f: &Food| if f.slug == "bot-ngot" { 0.0 } else { 100.0 };
        // The share of the energy that a nutrient gives. An estimated amount
        // may be more or less than we think: less oil means a larger share of
        // carbohydrate, so each is taken the way that is worse for `limit`.
        let share = |of: &dyn Fn(&Food) -> (f64, f64), kcal_per_g: f64, limit: f64| {
            let (mut most, mut whole) = (0.0, 0.0);
            for i in r.items() {
                let (Some(f), Some(g)) = (lib.food(&i.food), i.g) else {
                    continue;
                };
                let from = of(f).1 * kcal_per_g * g;
                let all = get(f, "nang-luong").unwrap_or(0.0) * g;
                let by = match i.assumed {
                    true if from * 100.0 > all * limit => MARGIN,
                    true => 1.0 / MARGIN,
                    false => 1.0,
                };
                most += from * by;
                whole += all * by;
            }
            Sum {
                value: sum(of).value * kcal_per_g / energy * 100.0,
                most: most / f64::max(whole, 1.0) * 100.0,
            }
        };
        let salt = sum(&|f| {
            let s = or(get(f, "natri"), f64::INFINITY);
            (
                s.0 * SALT_PER_SODIUM / 1000.0,
                s.1 * SALT_PER_SODIUM / 1000.0,
            )
        });
        let sat = |limit| {
            let fat = |f: &Food| {
                or(
                    get(f, "acid-beo-bao-hoa"),
                    get(f, "lipid").unwrap_or(unknown(f)),
                )
            };
            share(&fat, 9.0, limit)
        };
        let sugar = |f: &Food| {
            let free = matches!(f.group, FoodGroup::Other | FoodGroup::Drink)
                || SWEETENED.contains(&f.slug.as_str());
            if free {
                or(get(f, "duong"), get(f, "glucid").unwrap_or(unknown(f)))
            } else {
                (0.0, 0.0)
            }
        };
        let cholesterol = sum(&|f| {
            // Plants have none, whether the table says so or not.
            let animal = matches!(
                f.group,
                FoodGroup::Meat | FoodGroup::Fish | FoodGroup::Egg | FoodGroup::Dairy
            );
            or(
                get(f, "cholesterol"),
                if animal { f64::INFINITY } else { 0.0 },
            )
        });
        let carb = |f: &Food| or(get(f, "glucid"), unknown(f));
        let kind = |topic, is| Check {
            topic,
            state: if is { State::Over } else { State::Within },
            value: 0.0,
            limit: 0.0,
            names: Vec::new(),
        };
        let salt_limit = if matches!(r.group, RecipeGroup::Noodle | RecipeGroup::Rice) {
            SALT_MEAL
        } else {
            SALT_DISH
        };
        Self {
            salt: check(Topic::Salt, salt, 1, salt_limit, false, &for_salt),
            sat_fat: check(Topic::SatFat, sat(SAT_FAT), 0, SAT_FAT, true, &for_fat),
            sat_fat_lipids: check(
                Topic::SatFat,
                sat(SAT_FAT_LIPIDS),
                0,
                SAT_FAT_LIPIDS,
                true,
                &for_fat,
            ),
            free_sugar: check(
                Topic::FreeSugar,
                share(&sugar, 4.0, FREE_SUGAR),
                0,
                FREE_SUGAR,
                true,
                &for_sugar,
            ),
            // By 4 kcal a gram, fibre included, as labels do.
            carb: check(
                Topic::Carb,
                share(&carb, 4.0, CARB),
                0,
                CARB,
                false,
                &for_sugar,
            ),
            cholesterol: check(
                Topic::Cholesterol,
                cholesterol,
                0,
                CHOLESTEROL,
                false,
                &for_fat,
            ),
            fried: kind(Topic::Fried, fried(r)),
            cake: kind(Topic::Cake, r.group == RecipeGroup::Cake),
            purine: Self::purine(lib, r, &for_fat, check),
        }
    }

    /// Gout goes by kinds of food, as the guide does: our table has no
    /// purines. Seasoning in small amounts is left out.
    fn purine(
        lib: &Library,
        r: &Recipe,
        uncounted: &[String],
        check: impl Fn(Topic, Sum, i32, f64, bool, &[String]) -> Check,
    ) -> Vec<Check> {
        let names = |is: &dyn Fn(&Food) -> bool| {
            let mut names: Vec<String> = Vec::new();
            for i in r.items() {
                let hit = lib.food(&i.food).is_some_and(is);
                if hit && !names.contains(&i.name) {
                    names.push(i.name.clone());
                }
            }
            names
        };
        let mut avoid = names(&|f| {
            OFFAL_STOCK_SHELLFISH.contains(&f.slug.as_str()) || f.slug.starts_with("ruou-")
        });
        let loose: Vec<&String> = r
            .items()
            .filter(|i| lib.food(&i.food).is_none())
            .map(|i| &i.name)
            .collect();
        for n in &loose {
            if (stock(n) || shellfish_or_alcohol(n)) && !avoid.contains(n) {
                avoid.push((*n).clone());
            }
        }
        let meat_in = !names(&|f| matches!(f.group, FoodGroup::Meat | FoodGroup::Fish)).is_empty();
        let mut open = uncounted.to_vec();
        open.extend(
            loose
                .iter()
                .filter(|n| meat_in && some_water(n))
                .map(|n| (*n).clone()),
        );
        let avoid = Check {
            topic: Topic::Avoid,
            state: match (avoid.is_empty(), open.is_empty()) {
                (false, _) => State::Over,
                (true, false) => State::Unsure,
                (true, true) => State::Within,
            },
            value: 0.0,
            limit: 0.0,
            names: if avoid.is_empty() { open } else { avoid },
        };
        let mut disputed = names(&|f| {
            f.group == FoodGroup::Vegetable
                && (f.slug.starts_with("nam-") || f.slug.starts_with("mang-tay"))
        });
        for i in r.items() {
            let loose = lib.food(&i.food).is_none() && starts(&exact(&i.name), "nấm");
            if loose && !disputed.contains(&i.name) {
                disputed.push(i.name.clone());
            }
        }
        let disputed = Check {
            topic: Topic::Disputed,
            state: if disputed.is_empty() {
                State::Within
            } else {
                State::Unsure
            },
            value: 0.0,
            limit: 0.0,
            names: disputed,
        };
        let mut meat = Sum::default();
        for i in r.items() {
            let counts = lib.food(&i.food).is_some_and(|f| {
                matches!(
                    f.group,
                    FoodGroup::Meat | FoodGroup::Fish | FoodGroup::Legume
                )
            });
            if counts {
                let g = i.g.unwrap_or(0.0) / f64::from(r.servings);
                meat.value += g;
                meat.most += g
                    * if i.assumed { MARGIN } else { 1.0 }
                    * if DRY.contains(&i.food.as_str()) {
                        SOAKED
                    } else {
                        1.0
                    };
            }
        }
        vec![
            avoid,
            check(Topic::PurineFoods, meat, 0, PURINE_FOODS, false, uncounted),
            disputed,
        ]
    }

    fn fit(&self, condition: Condition) -> Fit {
        let checks: Vec<Check> = match condition {
            Condition::Diabetes => [
                &self.carb,
                &self.free_sugar,
                &self.fried,
                &self.cake,
                &self.sat_fat,
                &self.salt,
            ]
            .map(Clone::clone)
            .to_vec(),
            Condition::Pressure => [&self.salt, &self.fried, &self.sat_fat, &self.free_sugar]
                .map(Clone::clone)
                .to_vec(),
            Condition::Lipids => [
                &self.sat_fat_lipids,
                &self.cholesterol,
                &self.fried,
                &self.free_sugar,
                &self.salt,
            ]
            .map(Clone::clone)
            .to_vec(),
            Condition::Gout => self
                .purine
                .iter()
                .chain([&self.fried, &self.free_sugar, &self.sat_fat])
                .cloned()
                .collect(),
        };
        let near = |c: &Check| {
            c.state == State::Within || (c.excess() <= NEAR && !condition.main().contains(&c.topic))
        };
        let over = checks.iter().any(|c| c.state == State::Over);
        let unsure = checks.iter().any(|c| c.state == State::Unsure);
        let level = match (over, unsure) {
            (false, true) => Level::Unsure,
            (false, false) => Level::Within,
            (true, false) if checks.iter().all(near) => Level::Near,
            _ => Level::Over,
        };
        Fit {
            condition,
            level,
            checks,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fit(lib: &Library, slug: &str, c: Condition) -> Option<Fit> {
        let i = lib.recipes.iter().position(|r| r.slug == slug).unwrap();
        let fits = lib.traits(i).fits.as_ref()?;
        fits.iter().find(|f| f.condition == c).cloned()
    }

    #[test]
    fn the_guide_gives_the_same_limits() {
        let lib = Library::load().unwrap();
        let guide = lib.guides.iter().find(|g| g.meta.slug == GUIDE).unwrap();
        let n = |v| lib.lang.num(v);
        for text in [
            format!("dưới {}% năng lượng", n(FREE_SUGAR)),
            format!("dưới {}% năng lượng", n(SAT_FAT)),
            format!("dưới {}% năng lượng", n(SAT_FAT_LIPIDS)),
            format!("không quá {}% năng lượng", n(CARB)),
            format!("không quá {} g một món", n(SALT_DISH)),
            format!("{} g với món ăn cả bữa", n(SALT_MEAL)),
            format!("không quá {} mg", n(CHOLESTEROL)),
            format!("không quá {} g", n(PURINE_FOODS)),
        ] {
            assert!(guide.html.contains(&text), "the guide lacks “{text}”");
        }
    }

    #[test]
    fn what_is_not_counted_is_not_guessed() {
        for name in [
            "Nước",
            "Nước (tùy)",
            "Tiêu, ớt",
            "Tía tô, diếp cá",
            "Tinh chất khoai môn",
            "Nước ngâm",
            "Nấm mèo khô",
        ] {
            assert!(plain(name), "{name}");
        }
        for name in [
            "Tôm khô",
            "Nước hầm",
            "Nước mắm",
            "Hành phi",
            "Mắm tôm",
            "Bột ngọt",
            "Đường",
            "Muối ngâm",
            "Lạp xưởng",
            "Tiêu, ớt, tương ớt",
            // Nobody has looked at it yet.
            "Món gì đó mới",
        ] {
            assert!(!plain(name), "{name}");
        }
        for name in ["Ớt sa tế ở trên", "Cà chua khô", "Nước hấp gà", "Nước màu"]
        {
            assert!(!plain(name), "{name}");
        }
        assert!(plain("Nước nấu đậu") && !plain("Nước nấu vịt"));
        assert!(plain("Màu đỏ thực phẩm") && plain("Vani, màu cam"));
        assert!(stock("Nước nấu vịt") && stock("Viên súp gà") && !stock("Nước nấu đậu"));
        for name in ["Tôm khô", "Tép khô", "Rượu trắng", "Rượu mai quế lộ"] {
            assert!(shellfish_or_alcohol(name), "{name}");
        }
        for name in ["Rượu trắng rửa vịt", "Bánh phồng tôm", "Tỏi nguyên tép"] {
            assert!(!shellfish_or_alcohol(name), "{name}");
        }
        assert_eq!(stand_in("Lòng đỏ trứng muối", "long-do-trung"), Some(false));
        assert_eq!(stand_in("Lạp xưởng", "thit-nguoi"), Some(true));
        assert_eq!(stand_in("Bơ lạt", "bo"), None);
        assert!(stock("Nước hầm xương") && stock("Xương heo") && stock("Nước luộc gà"));
        assert!(!stock("Nước luộc trứng") && !stock("Nước"));
    }

    #[test]
    fn dishes_against_the_limits() {
        let lib = Library::load().unwrap();
        // Offal, prawns and stock are named.
        for (i, r) in lib.recipes.iter().enumerate() {
            let Some(fits) = &lib.traits(i).fits else {
                continue;
            };
            let has = |slug: &str| r.items().any(|x| x.food == slug);
            let gout = &fits[Condition::Gout as usize];
            assert_eq!(gout.condition, Condition::Gout);
            if has("tom") || has("gan-ga") || has("nuoc-dung-bo") {
                assert_eq!(gout.level, Level::Over, "{}", r.slug);
            }
            // What the recipes count as something milder.
            if r.items().any(|x| stand_in(&x.name, &x.food).is_some()) {
                assert_ne!(
                    fits[Condition::Pressure as usize].checks[0].state,
                    State::Within,
                    "{}",
                    r.slug
                );
            }
            // Fried dishes are never offered, nor bread and cakes with
            // diabetes.
            if r.tags.iter().any(|t| t == "Chiên") {
                assert!(fits.iter().all(|f| !f.listed()), "{}", r.slug);
            }
            if r.group == RecipeGroup::Cake {
                assert!(!fits[Condition::Diabetes as usize].listed(), "{}", r.slug);
            }
            // The figure over the limit is the one the page prints.
            let salt = (lib.recipe_facts(r).salt * 10.0).round() / 10.0;
            let check = &fits[Condition::Pressure as usize].checks[0];
            assert_eq!(
                (check.topic, check.value),
                (Topic::Salt, salt),
                "{}",
                r.slug
            );
            assert_eq!(check.state == State::Over, salt > check.limit, "{}", r.slug);
            for f in fits {
                if f.level == Level::Within {
                    assert!(f.checks.iter().all(|c| c.state == State::Within));
                }
                if f.level == Level::Near {
                    assert!(f.over().count() > 0 && f.excess() <= NEAR);
                    assert!(f.checks.iter().all(|c| c.state != State::Unsure));
                    let main = f.condition.main();
                    assert!(f.over().all(|c| !main.contains(&c.topic)), "{}", r.slug);
                }
            }
        }
        // Eaten with something else: nothing is said.
        assert!(fit(&lib, "banh-pho-tuoi-ep-may", Condition::Pressure).is_none());
        assert!(
            lib.recipes
                .iter()
                .enumerate()
                .filter(|(_, r)| r.group == RecipeGroup::Condiment)
                .all(|(i, _)| lib.traits(i).fits.is_none())
        );
        // Mushrooms leave gout open.
        let xoi = fit(&lib, "xoi-nam", Condition::Gout).unwrap();
        assert!(xoi.checks.iter().any(|c| c.state == State::Unsure));
    }
}
