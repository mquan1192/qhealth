//! Everyday questions against the real content. Each line: a question, then
//! the pages that answer it. The search is good when one of them is in the
//! first three results.

use qhealth_content::Library;

const QUESTIONS: &str = "
thiếu sắt ăn gì | /dinh-duong/sat /thuc-pham-chuc-nang/sat /thuc-pham?chat=sat
rau nào nhiều sắt | /dinh-duong/sat /thuc-pham?chat=sat
thực phẩm nhiều canxi | /dinh-duong/canxi /thuc-pham?chat=canxi
vitamin d có cần uống không | /dinh-duong/vitamin-d /thuc-pham-chuc-nang/vitamin-d
40 tuổi cần khám gì | /theo-tuoi/40-49-tuoi
khám sức khỏe 45 tuổi | /theo-tuoi/40-49-tuoi /huong-dan/kham-suc-khoe-dinh-ky
thuốc hạ sốt cho trẻ | /thuoc/paracetamol
đau đầu uống thuốc gì | /thuoc/paracetamol /thuoc/ibuprofen
trào ngược dạ dày | /thuoc/omeprazol
cao huyết áp | /thuoc/amlodipin /thuoc/losartan /dinh-duong/natri
huyết áp cao | /thuoc/amlodipin /thuoc/losartan /dinh-duong/natri
tiểu đường ăn gì | /dinh-duong/chat-xo /dinh-duong/duong /thuoc/metformin
mỡ máu cao | /thuoc/atorvastatin /dinh-duong/cholesterol
mỡ máu | /thuoc/atorvastatin /dinh-duong/cholesterol
trứng bao nhiêu calo | /thuc-pham/trung-ga /thuc-pham/trung-vit
khoai lang bao nhiêu calo | /thuc-pham/khoai-lang
bà bầu nên ăn gì | /theo-tuoi/mang-thai
lịch tiêm chủng cho bé | /huong-dan/tiem-chung-mo-rong /theo-tuoi/0-1-tuoi /theo-tuoi/1-5-tuoi
táo bón | /dinh-duong/chat-xo /huong-dan/cau-hoi-hang-ngay
cá | /thuc-pham/ca-thu /thuc-pham/ca-hoi /thuc-pham/ca-ro-phi
mất ngủ | /thuc-pham-chuc-nang/melatonin
uống nước bao nhiêu | /dinh-duong/nuoc
mỗi ngày uống bao nhiêu nước | /dinh-duong/nuoc
ăn dặm | /theo-tuoi/0-1-tuoi
trẻ 2 tuổi tiêm gì | /theo-tuoi/1-5-tuoi /huong-dan/tiem-chung-mo-rong
ăn bao nhiêu muối một ngày | /dinh-duong/natri /huong-dan/muoi-duong-chat-beo
người già nên khám gì | /theo-tuoi/65-tuoi-tro-len
thuốc đau bao tử | /thuoc/omeprazol /thuoc/thuoc-khang-acid-nhom-magie
sổ mũi hắt hơi | /thuoc/loratadin /thuoc/cetirizin /thuoc/clorpheniramin
bị tiêu chảy uống gì | /thuoc/oresol /thuoc/loperamid /thuoc/diosmectit
ho có đờm | /thuoc/acetylcystein
chảy máu chân răng thiếu chất gì | /dinh-duong/vitamin-c
ăn chay thiếu vitamin gì | /dinh-duong/vitamin-b12 /thuc-pham-chuc-nang/vitamin-b12
thực phẩm giàu đạm | /dinh-duong/protein /thuc-pham?chat=protein
xét nghiệm tiểu đường khi nào | /theo-tuoi/40-49-tuoi
chụp tuyến vú mấy tuổi | /theo-tuoi/40-49-tuoi
uống dầu cá có tác dụng gì | /thuc-pham-chuc-nang/omega-3-dau-ca /dinh-duong/omega-3
thuốc bổ mắt | /thuc-pham-chuc-nang/lutein
cân nặng chuẩn | /bmi
tôi có béo phì không | /bmi
khám sức khỏe miễn phí | /huong-dan/kham-suc-khoe-dinh-ky
thực đơn cho gia đình | /huong-dan/thuc-don-mau
rửa vết thương | /thuoc/povidon-iod /thuoc/natri-clorid-0-9
vitamin cho xương chắc khỏe | /dinh-duong/vitamin-d /dinh-duong/canxi /dinh-duong/vitamin-k /thuc-pham-chuc-nang/canxi
một ngày cần bao nhiêu calo | /dinh-duong/nang-luong /huong-dan/nhu-cau-nang-luong
khoai lang có tốt không | /thuc-pham/khoai-lang
đau khớp gối uống gì | /thuc-pham-chuc-nang/glucosamin
kháng sinh uống khi nào | /thuoc/amoxicilin
phở bò bao nhiêu calo | /mon-an/pho-bo
bún chả bao nhiêu calo | /mon-an/bun-cha
cơm tấm calo | /mon-an/com-tam
ăn xôi có béo không | /mon-an/xoi-xeo /mon-an/xoi-lac
bánh mì thịt bao nhiêu calo | /mon-an/banh-mi-thit
chả giò | /mon-an/nem-ran
tiểu đường kiêng gì | /huong-dan/tieu-duong-nen-an-gi
bệnh gút không nên ăn gì | /huong-dan/gut-nen-an-gi
axit uric cao | /huong-dan/gut-nen-an-gi
gan nhiễm mỡ | /huong-dan/gan-nhiem-mo-nen-an-gi
giải độc gan | /huong-dan/gan-nhiem-mo-nen-an-gi
cao huyết áp nên ăn gì | /huong-dan/tang-huyet-ap-nen-an-gi
máu nhiễm mỡ nên ăn gì | /huong-dan/mo-mau-nen-an-gi
sốt xuất huyết ngày thứ mấy nguy hiểm | /huong-dan/sot-xuat-huyet
tay chan mieng | /huong-dan/tay-chan-mieng
bé bị tay chân miệng | /huong-dan/tay-chan-mieng
hpv | /huong-dan/hpv-va-ung-thu-co-tu-cung
hạ đường huyết phải làm gì | /huong-dan/tieu-duong-nen-an-gi
cúm a có nguy hiểm không | /huong-dan/cum-mua
bệnh sởi | /huong-dan/soi
triệu chứng cúm | /huong-dan/cum-mua
kháng sinh chữa cúm | /huong-dan/cum-mua
đậu sốt cà chua | /mon-an/dau-sot-ca-chua
trẻ bị sởi có được tắm không | /huong-dan/soi /huong-dan/kiem-chung-loi-don
làm sao để giảm cân | /huong-dan/giam-can-an-toan
thuốc giảm cân ozempic | /huong-dan/giam-can-an-toan
mỗi ngày ăn mấy quả trứng | /huong-dan/cau-hoi-hang-ngay /thuc-pham/trung-ga
trẻ sốt bao nhiêu độ thì uống thuốc | /huong-dan/cau-hoi-hang-ngay /thuoc/paracetamol
trào ngược dạ dày nên ăn gì | /huong-dan/cau-hoi-hang-ngay
bị mất ngủ | /huong-dan/cau-hoi-hang-ngay /thuc-pham-chuc-nang/melatonin
uống chanh muối | /huong-dan/kiem-chung-loi-don
thải độc cơ thể | /huong-dan/kiem-chung-loi-don
dấu hiệu đột quỵ | /huong-dan/khan-cap
hóc dị vật | /huong-dan/khan-cap
sơ cứu bỏng | /huong-dan/khan-cap
sốt cao co giật | /huong-dan/khan-cap
số cấp cứu | /huong-dan/khan-cap
";

/// Written before the ranking was coded and not used to tune it.
const HELD_OUT: &str = "
thực phẩm giàu vitamin c | /dinh-duong/vitamin-c /thuc-pham?chat=vitamin-c
bé 6 tháng tuổi cần tiêm gì | /theo-tuoi/0-1-tuoi /huong-dan/tiem-chung-mo-rong
nổi mề đay uống thuốc gì | /thuoc/cetirizin /thuoc/loratadin /thuoc/clorpheniramin
đau răng uống thuốc gì | /thuoc/paracetamol /thuoc/ibuprofen
phụ nữ mang thai cần axit folic | /thuc-pham-chuc-nang/acid-folic /dinh-duong/vitamin-b9 /theo-tuoi/mang-thai
ăn chuối có tác dụng gì | /thuc-pham/chuoi
bánh mì bao nhiêu calo | /thuc-pham/banh-mi
collagen có tác dụng không | /thuc-pham-chuc-nang/collagen
uống vitamin tổng hợp có tốt không | /thuc-pham-chuc-nang/vitamin-tong-hop
thiếu iốt gây bệnh gì | /dinh-duong/iod
tiêm hpv mấy tuổi | /theo-tuoi/12-18-tuoi /theo-tuoi/6-11-tuoi /huong-dan/tiem-chung-mo-rong
60 tuổi nên làm gì | /theo-tuoi/50-64-tuoi
một ngày ăn bao nhiêu đường | /dinh-duong/duong /huong-dan/muoi-duong-chat-beo
nhỏ mắt bằng gì khi khô mắt | /thuoc/thuoc-nho-mat
say xe lệch múi giờ | /thuc-pham-chuc-nang/melatonin
trẻ em thiếu kẽm | /dinh-duong/kem /thuc-pham-chuc-nang/kem
bù nước khi tiêu chảy | /thuoc/oresol
thực phẩm nhiều chất xơ | /dinh-duong/chat-xo /thuc-pham?chat=chat-xo
panadol | /thuoc/paracetamol
sâm có bổ không | /thuc-pham-chuc-nang/nhan-sam
";

fn score(lib: &Library, set: &str) -> (usize, usize, Vec<String>) {
    let (mut good, mut all, mut missed) = (0, 0, Vec::new());
    for line in set.lines().filter(|l| !l.trim().is_empty()) {
        let (q, urls) = line.split_once(" | ").expect("question | urls");
        let hits = lib.search(q, 3);
        all += 1;
        if hits.iter().any(|h| urls.split(' ').any(|u| u == h.url)) {
            good += 1;
        } else {
            let got: Vec<&str> = hits.iter().map(|h| h.url.as_str()).collect();
            missed.push(format!("{q}: {got:?}"));
        }
    }
    (good, all, missed)
}

#[test]
fn everyday_questions_find_their_page() {
    let lib = Library::load().expect("content");
    let (good, all, missed) = score(&lib, QUESTIONS);
    println!("tuned: {good}/{all}\n{}", missed.join("\n"));
    let (g2, a2, m2) = score(&lib, HELD_OUT);
    println!("held out: {g2}/{a2}\n{}", m2.join("\n"));
    assert!(good * 100 >= all * 95, "{good}/{all}: {missed:#?}");
    assert!(g2 * 100 >= a2 * 85, "{g2}/{a2}: {m2:#?}");
}

#[test]
fn child_fever_never_leads_with_aspirin() {
    let lib = Library::load().expect("content");
    for q in [
        "thuốc hạ sốt cho trẻ",
        "thuoc ha sot cho tre em",
        "trẻ sốt uống gì",
        "con sốt dùng thuốc gì",
        "hạ sốt cho bé",
    ] {
        let hits = lib.search(q, 20);
        let at = |u: &str| hits.iter().position(|h| h.url == u);
        let para = at("/thuoc/paracetamol").unwrap_or_else(|| panic!("{q}: no paracetamol"));
        assert!(para < 3, "{q}: paracetamol at {para}");
        assert!(
            at("/thuoc/aspirin").is_none(),
            "{q}: aspirin offered for a child"
        );
    }
    // Asked for by name, it is there (its page carries the warning).
    assert_eq!(lib.search("aspirin cho trẻ em", 1)[0].url, "/thuoc/aspirin");
}

/// "Sốt" is a fever on this site, and a sauce only next to food.
#[test]
fn a_sauce_is_no_fever() {
    let lib = Library::load().expect("content");
    for q in ["sốt", "sot", "trẻ bị sốt", "sốt cao"] {
        for h in lib.search(q, 10) {
            let food = h.url.starts_with("/nau-an") || h.url.starts_with("/thuc-pham/");
            assert!(!food, "{q}: {}", h.url);
        }
    }
    for q in ["sườn sốt dầu hào", "suon sot dau hao"] {
        assert_eq!(lib.search(q, 1)[0].url, "/nau-an/suon-sot-dau-hao", "{q}");
    }
    assert_eq!(lib.search("sốt mận", 1)[0].url, "/thuc-pham/sot-man");
}

#[test]
fn whole_words_and_diacritics() {
    let lib = Library::load().expect("content");
    let urls =
        |q: &str| -> Vec<String> { lib.search(q, 10).iter().map(|h| h.url.clone()).collect() };
    assert!(!urls("cá").iter().any(|u| u == "/thuc-pham/cam"));
    assert!(!urls("đau đầu").iter().any(|u| u == "/thuc-pham/dau-an"));
    // No diacritics typed: still found.
    assert_eq!(urls("vitamin c")[0], "/dinh-duong/vitamin-c");
    assert!(urls("cao huyet ap").contains(&"/thuoc/amlodipin".to_owned()));
    // Both tone placements and decomposed input are the same word.
    assert_eq!(urls("sức khoẻ"), urls("sức khỏe"));
    assert_eq!(urls("ca\u{301}"), urls("cá"));
    // A topic the site does not cover gives nothing rather than noise.
    for q in ["viêm xoang", "thoát vị đĩa đệm", "rối loạn tiền đình"] {
        assert!(urls(q).is_empty(), "{q}: {:?}", urls(q));
    }
    assert!(urls("").is_empty() && urls("  ?! ").is_empty());
}

#[test]
fn suggestions_complete_the_last_word() {
    let lib = Library::load().expect("content");
    let first = |q: &str| lib.suggest(q, 8).first().map(|h| h.url.clone());
    assert_eq!(first("parac").as_deref(), Some("/thuoc/paracetamol"));
    assert_eq!(first("khoai la").as_deref(), Some("/thuc-pham/khoai-lang"));
    assert!(
        lib.suggest("cao huyết á", 8)
            .iter()
            .any(|h| h.url == "/thuoc/amlodipin")
    );
}

/// Hundreds of recipes hold "tôm" or "trứng": the food still comes first, and
/// one search keeps only the best of them.
#[test]
fn recipes_leave_room_for_the_rest() {
    let lib = Library::load().expect("content");
    for (q, first) in [
        ("tôm", "/thuc-pham/tom"),
        ("trứng gà", "/thuc-pham/trung-ga"),
    ] {
        let hits = lib.search(q, 50);
        let at = hits.iter().position(|h| h.url == first);
        assert!(at.is_some_and(|n| n < 3), "{q}: {at:?}");
        let recipes = hits.iter().filter(|h| h.url.starts_with("/nau-an/"));
        assert!(recipes.count() <= Library::MAX_RECIPES, "{q}");
    }
}
