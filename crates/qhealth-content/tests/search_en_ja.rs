//! Everyday questions in English and Japanese, as in `search_questions.rs`:
//! a question, then the pages that answer it, one of which must be in the
//! first three results. Addresses are written without `/en` and `/ja`.

use qhealth_content::{Lang, Library};

const EN: &str = "
what to eat for low iron | /dinh-duong/sat /thuc-pham-chuc-nang/sat /thuc-pham?chat=sat
foods high in calcium | /dinh-duong/canxi /thuc-pham?chat=canxi
do I need vitamin D | /dinh-duong/vitamin-d /thuc-pham-chuc-nang/vitamin-d
checkup at 40 years old | /theo-tuoi/40-49-tuoi /huong-dan/kham-suc-khoe-dinh-ky
fever medicine for children | /thuoc/paracetamol
headache medicine | /thuoc/paracetamol /thuoc/ibuprofen
acid reflux | /thuoc/omeprazol /thuoc/thuoc-khang-acid-nhom-magie
high blood pressure | /thuoc/amlodipin /thuoc/losartan /dinh-duong/natri
diabetes | /thuoc/metformin /dinh-duong/duong /dinh-duong/chat-xo
high cholesterol | /thuoc/atorvastatin /dinh-duong/cholesterol
calories in an egg | /thuc-pham/trung-ga /thuc-pham/trung-vit
sweet potato calories | /thuc-pham/khoai-lang
what should pregnant women eat | /theo-tuoi/mang-thai
vaccines for babies | /huong-dan/tiem-chung-mo-rong /theo-tuoi/0-1-tuoi /theo-tuoi/1-5-tuoi
constipation | /dinh-duong/chat-xo /huong-dan/cau-hoi-hang-ngay
insomnia | /thuc-pham-chuc-nang/melatonin
how much water should I drink a day | /dinh-duong/nuoc
how much salt per day | /dinh-duong/natri /huong-dan/muoi-duong-chat-beo
runny nose and sneezing | /thuoc/loratadin /thuoc/cetirizin /thuoc/clorpheniramin
diarrhea | /thuoc/oresol /thuoc/loperamid /thuoc/diosmectit
bleeding gums | /dinh-duong/vitamin-c
protein rich foods | /dinh-duong/protein /thuc-pham?chat=protein
fish oil benefits | /thuc-pham-chuc-nang/omega-3-dau-ca /dinh-duong/omega-3
am I overweight | /bmi
clean a wound | /thuoc/povidon-iod /thuoc/natri-clorid-0-9
how many calories in pho | /mon-an/pho-bo /mon-an/pho-ga
banh mi calories | /mon-an/banh-mi-thit /mon-an/banh-mi-trung
dengue fever | /huong-dan/sot-xuat-huyet
hand foot and mouth disease | /huong-dan/tay-chan-mieng
what to eat with gout | /huong-dan/gut-nen-an-gi
fatty liver diet | /huong-dan/gan-nhiem-mo-nen-an-gi
diabetes diet | /huong-dan/tieu-duong-nen-an-gi
flu symptoms | /huong-dan/cum-mua
antibiotics for flu | /huong-dan/cum-mua
dengue symptoms | /huong-dan/sot-xuat-huyet
measles rash | /huong-dan/soi
how to lose weight | /huong-dan/giam-can-an-toan
weight loss injection | /huong-dan/giam-can-an-toan
how many eggs a day | /huong-dan/cau-hoi-hang-ngay /thuc-pham/trung-ga
insomnia | /huong-dan/cau-hoi-hang-ngay /thuc-pham-chuc-nang/melatonin
do vaccines cause autism | /huong-dan/kiem-chung-loi-don
detox | /huong-dan/kiem-chung-loi-don
cervical cancer | /huong-dan/hpv-va-ung-thu-co-tu-cung
";

const EN_HELD_OUT: &str = "
foods rich in vitamin c | /dinh-duong/vitamin-c /thuc-pham?chat=vitamin-c
6 month old baby vaccines | /theo-tuoi/0-1-tuoi /huong-dan/tiem-chung-mo-rong
hives treatment | /thuoc/cetirizin /thuoc/loratadin /thuoc/clorpheniramin
toothache | /thuoc/paracetamol /thuoc/ibuprofen
folic acid in pregnancy | /thuc-pham-chuc-nang/acid-folic /dinh-duong/vitamin-b9 /theo-tuoi/mang-thai
banana nutrition | /thuc-pham/chuoi
does collagen work | /thuc-pham-chuc-nang/collagen
iodine deficiency | /dinh-duong/iod
hpv vaccine age | /theo-tuoi/12-18-tuoi /theo-tuoi/6-11-tuoi /huong-dan/tiem-chung-mo-rong
health check at 60 | /theo-tuoi/50-64-tuoi /huong-dan/kham-suc-khoe-dinh-ky
how much sugar a day | /dinh-duong/duong /huong-dan/muoi-duong-chat-beo
dry eyes drops | /thuoc/thuoc-nho-mat
jet lag | /thuc-pham-chuc-nang/melatonin
high fibre foods | /dinh-duong/chat-xo /thuc-pham?chat=chat-xo
tylenol | /thuoc/paracetamol
";

const JA: &str = "
鉄分不足 食べ物 | /dinh-duong/sat /thuc-pham-chuc-nang/sat /thuc-pham?chat=sat
カルシウムの多い食品 | /dinh-duong/canxi /thuc-pham?chat=canxi
ビタミンDは必要ですか | /dinh-duong/vitamin-d /thuc-pham-chuc-nang/vitamin-d
40歳の健康診断 | /theo-tuoi/40-49-tuoi /huong-dan/kham-suc-khoe-dinh-ky
子どもの熱 薬 | /thuoc/paracetamol
頭痛薬 | /thuoc/paracetamol /thuoc/ibuprofen
胃酸逆流 | /thuoc/omeprazol /thuoc/thuoc-khang-acid-nhom-magie
血圧が高い | /thuoc/amlodipin /thuoc/losartan /dinh-duong/natri
糖尿病 | /thuoc/metformin /dinh-duong/duong /dinh-duong/chat-xo
コレステロールが高い | /thuoc/atorvastatin /dinh-duong/cholesterol
卵のカロリー | /thuc-pham/trung-ga /thuc-pham/trung-vit
さつまいも カロリー | /thuc-pham/khoai-lang
妊婦は何を食べるべき | /theo-tuoi/mang-thai
赤ちゃんの予防接種 | /huong-dan/tiem-chung-mo-rong /theo-tuoi/0-1-tuoi /theo-tuoi/1-5-tuoi
便秘 | /dinh-duong/chat-xo
眠れない | /thuc-pham-chuc-nang/melatonin
1日に水をどれくらい飲む | /dinh-duong/nuoc
塩分 1日 | /dinh-duong/natri /huong-dan/muoi-duong-chat-beo
鼻水 くしゃみ | /thuoc/loratadin /thuoc/cetirizin /thuoc/clorpheniramin
下痢 | /thuoc/oresol /thuoc/loperamid /thuoc/diosmectit
歯ぐきの出血 | /dinh-duong/vitamin-c
タンパク質が多い食べ物 | /dinh-duong/protein /thuc-pham?chat=protein
魚油 効果 | /thuc-pham-chuc-nang/omega-3-dau-ca /dinh-duong/omega-3
太りすぎかどうか | /bmi
傷の消毒 | /thuoc/povidon-iod /thuoc/natri-clorid-0-9
フォーのカロリー | /mon-an/pho-bo /mon-an/pho-ga
バインミー カロリー | /mon-an/banh-mi-thit /mon-an/banh-mi-trung /thuc-pham/banh-mi
デング熱 | /huong-dan/sot-xuat-huyet
手足口病 | /huong-dan/tay-chan-mieng
痛風 食事 | /huong-dan/gut-nen-an-gi
インフルエンザ | /huong-dan/cum-mua
はしか | /huong-dan/soi
減量 薬 | /huong-dan/giam-can-an-toan
卵 1日何個 | /huong-dan/cau-hoi-hang-ngay /thuc-pham/trung-ga
ワクチン 自閉症 | /huong-dan/kiem-chung-loi-don
脂肪肝 | /huong-dan/gan-nhiem-mo-nen-an-gi
糖尿病の食事 | /huong-dan/tieu-duong-nen-an-gi
子宮頸がん | /huong-dan/hpv-va-ung-thu-co-tu-cung
";

const JA_HELD_OUT: &str = "
ビタミンCが多い食品 | /dinh-duong/vitamin-c /thuc-pham?chat=vitamin-c
生後6か月 ワクチン | /theo-tuoi/0-1-tuoi /huong-dan/tiem-chung-mo-rong
じんましんの薬 | /thuoc/cetirizin /thuoc/loratadin /thuoc/clorpheniramin
歯が痛い | /thuoc/paracetamol /thuoc/ibuprofen
妊娠中の葉酸 | /thuc-pham-chuc-nang/acid-folic /dinh-duong/vitamin-b9 /theo-tuoi/mang-thai
バナナの栄養 | /thuc-pham/chuoi
コラーゲンは効果がある？ | /thuc-pham-chuc-nang/collagen
ヨウ素不足 | /dinh-duong/iod
HPVワクチン 何歳 | /theo-tuoi/12-18-tuoi /theo-tuoi/6-11-tuoi /huong-dan/tiem-chung-mo-rong
60歳 検査 | /theo-tuoi/50-64-tuoi /huong-dan/kham-suc-khoe-dinh-ky
砂糖は1日何グラムまで | /dinh-duong/duong /huong-dan/muoi-duong-chat-beo
目の乾き 目薬 | /thuoc/thuoc-nho-mat
時差ぼけ | /thuc-pham-chuc-nang/melatonin
食物繊維の多い食べ物 | /dinh-duong/chat-xo /thuc-pham?chat=chat-xo
アセトアミノフェン | /thuoc/paracetamol
";

fn library(lang: Lang) -> Library {
    let libs = Library::load_all().unwrap_or_else(|e| panic!("{}", e.join("\n")));
    libs.into_iter().find(|l| l.lang == lang).unwrap()
}

fn urls(lib: &Library, q: &str, limit: usize) -> Vec<String> {
    let base = lib.lang.base();
    lib.search(q, limit)
        .iter()
        .map(|h| h.url.strip_prefix(base).expect("own language").to_owned())
        .collect()
}

fn share_found(lib: &Library, set: &str) -> (usize, Vec<String>) {
    let mut all = 0;
    let mut missed = Vec::new();
    for line in set.lines().filter(|l| !l.is_empty()) {
        let (q, want) = line.split_once(" | ").expect("question | urls");
        let got = urls(lib, q, 3);
        all += 1;
        if !got.iter().any(|u| want.split(' ').any(|w| w == u)) {
            missed.push(format!("{q}: {got:?}"));
        }
    }
    println!(
        "{:?}: {}/{all}\n{}",
        lib.lang,
        all - missed.len(),
        missed.join("\n")
    );
    ((all - missed.len()) * 100 / all, missed)
}

#[test]
#[ignore = "hidden language"]
fn english_questions_find_their_page() {
    let lib = library(Lang::En);
    let (tuned, m1) = share_found(&lib, EN);
    let (held_out, m2) = share_found(&lib, EN_HELD_OUT);
    assert!(tuned >= 95, "{m1:#?}");
    assert!(held_out >= 85, "{m2:#?}");
}

#[test]
#[ignore = "hidden language"]
fn japanese_questions_find_their_page() {
    let lib = library(Lang::Ja);
    let (tuned, m1) = share_found(&lib, JA);
    let (held_out, m2) = share_found(&lib, JA_HELD_OUT);
    assert!(tuned >= 95, "{m1:#?}");
    assert!(held_out >= 85, "{m2:#?}");
}

#[test]
#[ignore = "hidden language"]
fn child_fever_never_offers_aspirin() {
    for (lang, questions, by_name) in [
        (
            Lang::En,
            [
                "fever medicine for children",
                "my baby has a fever",
                "pain reliever for kids",
                "toddler fever",
            ],
            "aspirin for children",
        ),
        (
            Lang::Ja,
            [
                "子どもの熱 薬",
                "赤ちゃん 発熱",
                "子供の痛み止め",
                "小児 解熱",
            ],
            "子どもにアスピリン",
        ),
    ] {
        let lib = library(lang);
        for q in questions {
            let got = urls(&lib, q, 50);
            let para = got.iter().position(|u| u == "/thuoc/paracetamol");
            assert!(para.is_some_and(|p| p < 3), "{q}: {got:?}");
            assert!(!got.iter().any(|u| u == "/thuoc/aspirin"), "{q}: aspirin");
        }
        assert_eq!(urls(&lib, by_name, 1), ["/thuoc/aspirin"]);
    }
}

#[test]
#[ignore = "hidden language"]
fn unknown_topics_give_nothing() {
    let en = library(Lang::En);
    for q in ["sinusitis", "vertigo", "football results", " ?! "] {
        assert!(urls(&en, q, 5).is_empty(), "{q}: {:?}", urls(&en, q, 5));
    }
    let ja = library(Lang::Ja);
    for q in ["副鼻腔炎", "坐骨神経痛", "サッカーの結果", "　？"] {
        assert!(urls(&ja, q, 5).is_empty(), "{q}: {:?}", urls(&ja, q, 5));
    }
}

#[test]
#[ignore = "hidden language"]
fn suggestions_complete_the_last_word() {
    let first = |lang, q: &str| library(lang).suggest(q, 8).first().map(|h| h.url.clone());
    assert_eq!(
        first(Lang::En, "parac").as_deref(),
        Some("/en/thuoc/paracetamol")
    );
    assert_eq!(
        first(Lang::En, "sweet po").as_deref(),
        Some("/en/thuc-pham/khoai-lang")
    );
    assert_eq!(
        first(Lang::Ja, "パラセ").as_deref(),
        Some("/ja/thuoc/paracetamol")
    );
}
