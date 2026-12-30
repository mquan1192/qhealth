//! The content model. Every TOML file under `content/` is read as a
//! [`FileDoc`]: any of the arrays may appear, unknown keys are errors.
//! The authoring rules are in docs/brief/02-CONTENT.md.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::law::Law;

/// One TOML content file.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileDoc {
    #[serde(default)]
    pub source: Vec<Source>,
    #[serde(default)]
    pub nutrient: Vec<Nutrient>,
    #[serde(default)]
    pub food: Vec<Food>,
    #[serde(default)]
    pub dish: Vec<Dish>,
    #[serde(default)]
    pub recipe: Vec<Recipe>,
    #[serde(default)]
    pub stage: Vec<Stage>,
    #[serde(default)]
    pub medicine: Vec<Medicine>,
    #[serde(default)]
    pub supplement: Vec<Supplement>,
    #[serde(default)]
    pub channel: Vec<Channel>,
    #[serde(default)]
    pub video: Vec<Video>,
    /// Legal documents that QLaw holds.
    #[serde(default)]
    pub law: Vec<Law>,
}

/// Where a statement comes from. Every item cites at least one source id.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub publisher: String,
    pub url: String,
    /// Publication or update date as the source gives it (`2016`, `2023-05`, `2023-05-10`).
    pub date: String,
    /// When we last read it, `YYYY-MM-DD`.
    pub accessed: String,
    pub kind: SourceKind,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// A legal document (luật, nghị định, thông tư, quyết định).
    Law,
    /// A guideline or publication of a health authority (Bộ Y tế, Viện Dinh dưỡng, WHO).
    Official,
    /// A data set (food composition tables).
    Database,
    /// A peer-reviewed study, review or evidence summary.
    Research,
    /// A reference work for the public (MedlinePlus, NIH ODS fact sheets).
    Reference,
    /// A video.
    Video,
    /// A news article.
    News,
}

impl SourceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Law => "Văn bản pháp luật",
            Self::Official => "Cơ quan y tế",
            Self::Database => "Cơ sở dữ liệu",
            Self::Research => "Nghiên cứu",
            Self::Reference => "Tài liệu tham khảo",
            Self::Video => "Video",
            Self::News => "Báo chí",
        }
    }
}

/// A nutrient: energy, macronutrient, vitamin, mineral or other.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nutrient {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    /// Other names people search for (`vitamin B9`, `axit folic`).
    #[serde(default)]
    pub aliases: Vec<String>,
    pub group: NutrientGroup,
    /// Unit used in intakes and food tables (`kcal`, `g`, `mg`, `µg`).
    pub unit: String,
    pub summary: String,
    #[serde(default)]
    pub roles: Vec<String>,
    /// Foods rich in this nutrient, in words.
    #[serde(default)]
    pub food_sources: Vec<String>,
    #[serde(default)]
    pub deficiency: Vec<String>,
    #[serde(default)]
    pub excess: Vec<String>,
    /// Recommended intakes by group.
    #[serde(default)]
    pub intake: Vec<Intake>,
    #[serde(default)]
    pub upper_limit: String,
    #[serde(default)]
    pub tips: Vec<String>,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NutrientGroup {
    Energy,
    Macro,
    Vitamin,
    Mineral,
    Other,
}

impl NutrientGroup {
    pub const ALL: [Self; 5] = [
        Self::Energy,
        Self::Macro,
        Self::Vitamin,
        Self::Mineral,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Energy => "Năng lượng",
            Self::Macro => "Chất sinh năng lượng và chất xơ",
            Self::Vitamin => "Vitamin",
            Self::Mineral => "Chất khoáng",
            Self::Other => "Nước và chất khác",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Energy => "energy",
            Self::Macro => "macro",
            Self::Vitamin => "vitamin",
            Self::Mineral => "mineral",
            Self::Other => "other",
        }
    }
}

/// A recommended intake for one group of people.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intake {
    /// Who (`Nam 19–29 tuổi`, `Phụ nữ có thai`).
    pub who: String,
    /// The amount with its unit, as the source gives it (`2.200 kcal`, `800 µg`).
    pub amount: String,
    #[serde(default)]
    pub note: String,
    /// The source of this row; falls back to the nutrient's first ref.
    #[serde(default)]
    pub r#ref: String,
    /// Set on loading, see [`Intake::sex_of`].
    #[serde(skip)]
    pub sex: Option<Sex>,
}

impl Intake {
    /// The sex this row is for, read from how `who` starts: `Nam 20–29 tuổi`
    /// is for men; `Nữ …`, `Phụ nữ có thai` and `Bà mẹ cho con bú` are for
    /// women. `Nam, nữ …` and every other group is for everyone.
    pub fn sex_of(w: &str) -> Option<Sex> {
        if w.starts_with("Nam ") {
            Some(Sex::Nam)
        } else if w.starts_with("Nữ ") || w.starts_with("Phụ nữ") || w.starts_with("Bà mẹ")
        {
            Some(Sex::Nu)
        } else {
            None
        }
    }
}

/// Who a recommendation is only for. Most are for everyone and carry none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    Nam,
    Nu,
}

impl Sex {
    pub fn key(self) -> &'static str {
        match self {
            Self::Nam => "nam",
            Self::Nu => "nu",
        }
    }

    pub fn for_whom(self) -> &'static str {
        match self {
            Self::Nam => "Dành cho nam",
            Self::Nu => "Dành cho nữ",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::Nam => "♂\u{fe0e}",
            Self::Nu => "♀\u{fe0e}",
        }
    }
}

/// A food with its composition per 100 g edible part.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Food {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub group: FoodGroup,
    #[serde(default)]
    pub summary: String,
    /// Nutrient slug -> amount per 100 g, in that nutrient's unit.
    #[serde(default)]
    pub per_100g: BTreeMap<String, f64>,
    #[serde(default)]
    pub notes: Vec<String>,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoodGroup {
    Grain,
    Tuber,
    Legume,
    Vegetable,
    Fruit,
    Meat,
    Fish,
    Egg,
    Dairy,
    Fat,
    Nut,
    Drink,
    Other,
}

impl FoodGroup {
    pub const ALL: [Self; 13] = [
        Self::Grain,
        Self::Tuber,
        Self::Legume,
        Self::Vegetable,
        Self::Fruit,
        Self::Meat,
        Self::Fish,
        Self::Egg,
        Self::Dairy,
        Self::Fat,
        Self::Nut,
        Self::Drink,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Grain => "Ngũ cốc",
            Self::Tuber => "Khoai củ",
            Self::Legume => "Đậu đỗ",
            Self::Vegetable => "Rau",
            Self::Fruit => "Quả",
            Self::Meat => "Thịt",
            Self::Fish => "Cá và hải sản",
            Self::Egg => "Trứng",
            Self::Dairy => "Sữa",
            Self::Fat => "Dầu mỡ",
            Self::Nut => "Hạt",
            Self::Drink => "Đồ uống",
            Self::Other => "Khác",
        }
    }
}

/// A common dish. It carries no nutrition figures of its own: they are the sum
/// of its ingredients (see [`crate::Library::dish_facts`]).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dish {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub group: DishGroup,
    /// What one portion is (`1 tô`).
    pub serving: String,
    pub summary: String,
    /// The assumed portion, in grams of each food as its table describes it.
    pub ingredients: Vec<Ingredient>,
    #[serde(default)]
    pub notes: Vec<String>,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ingredient {
    /// Slug of a food.
    pub food: String,
    pub g: f64,
    /// Set when the food stands in for something else (`bánh tráng`).
    #[serde(default)]
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DishGroup {
    Noodle,
    Rice,
    Cake,
    Savoury,
    Sweet,
}

impl DishGroup {
    pub const ALL: [Self; 5] = [
        Self::Noodle,
        Self::Rice,
        Self::Cake,
        Self::Savoury,
        Self::Sweet,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Noodle => "Phở, bún, miến, mì",
            Self::Rice => "Cơm, xôi, cháo",
            Self::Cake => "Bánh và món cuốn",
            Self::Savoury => "Món ăn với cơm",
            Self::Sweet => "Đồ ngọt, đồ uống",
        }
    }
}

/// How to cook a dish, taken from a video with its owner's consent. Like a
/// [`Dish`], it carries no nutrition figures: they are computed.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub group: RecipeGroup,
    /// What people look for it by: the main food, the way of cooking.
    #[serde(default)]
    pub tags: Vec<String>,
    /// How many portions the amounts make.
    pub servings: u32,
    /// Minutes at the stove, and minutes of waiting (soaking, simmering,
    /// chilling) in which something else can be done. Our estimates.
    pub work: u32,
    pub wait: u32,
    pub tools: Vec<String>,
    /// Choosing, swapping, preparing ahead, what goes wrong.
    pub tips: Vec<Tip>,
    pub summary: String,
    /// The finished dish: a file of `web/recipes/`, see [`Recipe::photo_file`].
    pub photo: String,
    pub photo_alt: String,
    /// The drawing at the top of the picture; the last step's when empty.
    #[serde(default)]
    pub cover: String,
    /// A health risk of the recipe as the video shows it; also on the picture.
    #[serde(default)]
    pub warning: String,
    #[serde(default)]
    pub warning_more: String,
    pub video: RecipeVideo,
    pub parts: Vec<RecipePart>,
    pub steps: Vec<RecipeStep>,
    #[serde(default)]
    pub lighter: Vec<Lighter>,
    #[serde(default)]
    pub notes: Vec<String>,
    pub refs: Vec<String>,
}

impl Recipe {
    pub fn items(&self) -> impl Iterator<Item = &RecipeItem> + Clone {
        self.parts.iter().flat_map(|p| &p.items)
    }

    pub fn cover(&self) -> &str {
        match self.steps.last() {
            Some(last) if self.cover.is_empty() => &last.art,
            _ => &self.cover,
        }
    }

    /// The logical name of a photo, for the assets.
    pub fn photo_file(&self, name: &str) -> String {
        format!("recipes/{}-{name}.webp", self.slug)
    }

    /// Every photo of the page: the dish first, then the steps.
    pub fn photos(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.photo.as_str()).chain(
            self.steps
                .iter()
                .flat_map(|s| s.photos.iter().map(|p| p.file.as_str())),
        )
    }
}

/// The video a recipe comes from. Kept apart from [`Channel`], the list of
/// doctors' channels.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeVideo {
    pub id: String,
    pub channel: String,
    pub channel_url: String,
    /// The channel's name on YouTube, as people type it (`@DiễmNauy`).
    pub handle: String,
    pub channel_id: String,
    /// When we watched it, `YYYY-MM-DD`.
    pub viewed: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipePart {
    pub title: String,
    pub items: Vec<RecipeItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeItem {
    pub name: String,
    /// Slug of a food; empty when the item is not counted.
    #[serde(default)]
    pub food: String,
    #[serde(default)]
    pub g: Option<f64>,
    #[serde(default)]
    pub qty: Option<f64>,
    #[serde(default)]
    pub unit: String,
    /// The grams are our estimate, the video gives none.
    #[serde(default)]
    pub assumed: bool,
    /// The figures are borrowed from an animal food (mushroom seasoning
    /// counted as chicken powder), but the ingredient itself has none.
    #[serde(default)]
    pub meatless: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeStep {
    pub title: String,
    /// Name of a drawing of `web/art/`.
    pub art: String,
    /// Seconds in the video.
    pub start: u32,
    pub end: u32,
    /// The whole step in a few sentences, for the picture.
    pub brief: String,
    /// How long, "90–120 phút", and how hot, "Lửa nhỏ"; short, both are also
    /// on the picture.
    #[serde(default)]
    pub time: String,
    #[serde(default)]
    pub heat: String,
    /// What the step needs, with the amounts of the whole recipe.
    #[serde(default)]
    pub uses: Vec<String>,
    /// The step slowly, one action at a time, for the page.
    pub body: Vec<String>,
    /// How to see that the step is done.
    #[serde(default)]
    pub done: String,
    #[serde(default)]
    pub tip: String,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub photos: Vec<Photo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tip {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Photo {
    pub file: String,
    pub alt: String,
}

/// A swap that takes `g` grams of a food out of the whole recipe.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lighter {
    pub text: String,
    pub food: String,
    pub g: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecipeGroup {
    Soup,
    Braise,
    StirFry,
    FryGrill,
    Steam,
    Salad,
    Noodle,
    Rice,
    Cake,
    Condiment,
}

impl RecipeGroup {
    pub const ALL: [Self; 10] = [
        Self::Soup,
        Self::Braise,
        Self::StirFry,
        Self::FryGrill,
        Self::Steam,
        Self::Salad,
        Self::Noodle,
        Self::Rice,
        Self::Cake,
        Self::Condiment,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Soup => "Canh, lẩu",
            Self::Braise => "Kho, rim",
            Self::StirFry => "Xào",
            Self::FryGrill => "Chiên, nướng",
            Self::Steam => "Hấp, luộc",
            Self::Salad => "Gỏi, nộm",
            Self::Noodle => "Bún, phở, cháo",
            Self::Rice => "Cơm, xôi",
            Self::Cake => "Bánh, chè",
            Self::Condiment => "Nước chấm, đồ chua",
        }
    }

    /// In the address: `/nau-an?nhom=canh`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Soup => "canh",
            Self::Braise => "kho",
            Self::StirFry => "xao",
            Self::FryGrill => "chien-nuong",
            Self::Steam => "hap-luoc",
            Self::Salad => "goi",
            Self::Noodle => "bun-pho-chao",
            Self::Rice => "com-xoi",
            Self::Cake => "banh-che",
            Self::Condiment => "nuoc-cham-do-chua",
        }
    }
}

/// A life stage with what to do to prevent disease.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub slug: String,
    pub name: String,
    /// Display range (`0–1 tuổi`).
    pub ages: String,
    /// Start of the range in years, for sorting.
    pub from_years: f32,
    pub summary: String,
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub kind: ActionKind,
    pub title: String,
    #[serde(default)]
    pub detail: String,
    /// How often or when (`mỗi năm`, `lúc 2 tháng tuổi`).
    #[serde(default)]
    pub when: String,
    /// Set only when the action is for one sex (cervical screening, prostate).
    #[serde(default)]
    pub sex: Option<Sex>,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Vaccine,
    Screening,
    Checkup,
    Nutrition,
    Activity,
    Sleep,
    Habit,
    Safety,
}

impl Stage {
    /// True when some action is for one sex only, so the page offers the
    /// men/women filter.
    pub fn has_sex_specific(&self) -> bool {
        self.actions.iter().any(|a| a.sex.is_some())
    }
}

impl Nutrient {
    /// True when some intake row is for one sex only.
    pub fn intake_has_sex(&self) -> bool {
        self.intake.iter().any(|i| i.sex.is_some())
    }
}

impl ActionKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vaccine => "Tiêm chủng",
            Self::Screening => "Tầm soát",
            Self::Checkup => "Khám định kỳ",
            Self::Nutrition => "Dinh dưỡng",
            Self::Activity => "Vận động",
            Self::Sleep => "Giấc ngủ",
            Self::Habit => "Thói quen",
            Self::Safety => "An toàn",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Vaccine => "vaccine",
            Self::Screening => "screening",
            Self::Checkup => "checkup",
            Self::Nutrition => "nutrition",
            Self::Activity => "activity",
            Self::Sleep => "sleep",
            Self::Habit => "habit",
            Self::Safety => "safety",
        }
    }
}

/// A medicine common in Vietnamese households. Public pages carry no dosage:
/// dosing belongs to the prescriber, the label and the private vault.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Medicine {
    pub slug: String,
    /// Active ingredient (INN, Vietnamese spelling).
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    /// Common brand names, for search only.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Therapeutic group (`Hạ sốt, giảm đau`).
    pub group: String,
    pub status: RxStatus,
    #[serde(default)]
    pub status_note: String,
    pub summary: String,
    #[serde(default)]
    pub uses: Vec<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    /// Who must not use it or must ask first.
    #[serde(default)]
    pub avoid: Vec<String>,
    #[serde(default)]
    pub interactions: Vec<String>,
    /// Children must not take it unless a doctor says so: the search does
    /// not offer it for a question about a child.
    #[serde(default)]
    pub not_for_children: bool,
    /// Listed below medicines with the same use that are safer to try first
    /// (ibuprofen after paracetamol: a fever here may be dengue).
    #[serde(default)]
    pub second_choice: bool,
    /// Belongs in a family medicine cabinet.
    #[serde(default)]
    pub cabinet: bool,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RxStatus {
    /// Thuốc không kê đơn.
    Otc,
    /// Thuốc kê đơn.
    Rx,
    /// Depends on strength or form (see `status_note`).
    Mixed,
    /// Not confirmed from the approved label or DAV record.
    Unknown,
}

impl RxStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Otc => "Không kê đơn (DM 2017)",
            Self::Rx => "Kê đơn",
            Self::Mixed => "Tuỳ dạng, hàm lượng",
            Self::Unknown => "Chưa xác định",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Otc => "otc",
            Self::Rx => "rx",
            Self::Mixed => "mixed",
            Self::Unknown => "unknown",
        }
    }
}

/// A dietary supplement (thực phẩm bảo vệ sức khỏe) with the evidence for it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Supplement {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub name_en: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    /// The nutrient page it relates to, if any.
    #[serde(default)]
    pub nutrient: String,
    pub evidence: Evidence,
    pub summary: String,
    #[serde(default)]
    pub may_help: Vec<String>,
    #[serde(default)]
    pub not_shown: Vec<String>,
    #[serde(default)]
    pub cautions: Vec<String>,
    #[serde(default)]
    pub food_first: String,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    /// Clear benefit for defined groups.
    Strong,
    /// Benefit in some groups, mixed results.
    Moderate,
    /// Little or no evidence of benefit.
    Limited,
    /// Evidence of harm or advice against routine use.
    Against,
}

impl Evidence {
    pub fn label(self) -> &'static str {
        match self {
            Self::Strong => "Bằng chứng rõ, cho đúng đối tượng",
            Self::Moderate => "Bằng chứng một phần",
            Self::Limited => "Ít hoặc chưa có bằng chứng",
            Self::Against => "Khuyến cáo không dùng thường quy",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Strong => "strong",
            Self::Moderate => "moderate",
            Self::Limited => "limited",
            Self::Against => "against",
        }
    }
}

/// A YouTube channel on the allow-list.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Channel {
    pub slug: String,
    pub name: String,
    pub url: String,
    /// YouTube channel id (`UC…`): only videos from listed ids are shown.
    pub channel_id: String,
    pub who: String,
    pub trust: Trust,
    #[serde(default)]
    pub note: String,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trust {
    /// A health authority or hospital speaking officially.
    Official,
    /// A hospital's own channel (public or private; private ones may promote services).
    Hospital,
    /// A named doctor with credentials checked in independent sources.
    Doctor,
    /// One doctor's opinion: check against official guidance.
    Opinion,
}

impl Trust {
    pub fn label(self) -> &'static str {
        match self {
            Self::Official => "Cơ quan y tế",
            Self::Hospital => "Kênh bệnh viện",
            Self::Doctor => "Bác sĩ đã xác minh",
            Self::Opinion => "Ý kiến cá nhân bác sĩ",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Hospital => "hospital",
            Self::Doctor => "doctor",
            Self::Opinion => "opinion",
        }
    }
}

/// A video in the index. Summaries are our own words, never a transcript.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Video {
    /// YouTube video id (11 characters).
    pub id: String,
    pub title: String,
    /// Channel slug.
    pub channel: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub summary: String,
    /// Uploader channel id seen for this video; must equal the channel's id
    /// before the video counts as checked.
    #[serde(default)]
    pub checked: bool,
}

/// A long-form page written in Markdown (`content/guides/*.md`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuideMeta {
    pub slug: String,
    pub title: String,
    pub summary: String,
    /// Other words people search for, for search only.
    #[serde(default)]
    pub keywords: String,
    /// Where it is listed (`bo-y-te`, `benh`, `hoi-dap`, `khan-cap`,
    /// `gioi-thieu`).
    pub section: String,
    #[serde(default)]
    pub order: u32,
    pub reviewed: String,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Guide {
    pub meta: GuideMeta,
    /// Rendered HTML (raw HTML in the Markdown is escaped).
    pub html: String,
    /// The Markdown source, for search.
    pub body: String,
}
