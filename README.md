<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:0b3b2e,55:0f6b52,100:2563a8&height=190&section=header&text=QHealth&fontSize=56&fontColor=ffffff&fontAlignY=36&desc=S%E1%BB%95%20tay%20s%E1%BB%A9c%20kh%E1%BB%8Fe%20gia%20%C4%91%C3%ACnh%20%C2%B7%20m%E1%BB%8Di%20%C4%91i%E1%BB%81u%20%C4%91%E1%BB%81u%20c%C3%B3%20ngu%E1%BB%93n&descSize=18&descAlignY=58" width="100%" alt="QHealth · sổ tay sức khỏe gia đình, mọi điều đều có nguồn" />

**QHealth** là web giúp cả nhà tra dinh dưỡng, thực phẩm, việc cần làm theo tuổi, thuốc và thực phẩm chức năng, kèm nguồn. Trang dùng tiếng Việt; bản tiếng Anh và tiếng Nhật tạm ẩn. Viết bằng Rust, chạy trên máy chủ gia đình bằng một file duy nhất.

[![Rust](https://img.shields.io/badge/Rust-axum-8a1c12?style=for-the-badge&logo=rust&logoColor=white)](#-kỹ-thuật-nổi-bật)
[![CI](https://img.shields.io/github/actions/workflow/status/mquan1192/qhealth/ci.yml?branch=main&style=for-the-badge&label=CI)](https://github.com/mquan1192/qhealth/actions/workflows/ci.yml)
[![Giấy phép](https://img.shields.io/badge/Gi%E1%BA%A5y_ph%C3%A9p-Apache_2.0-555?style=for-the-badge)](LICENSE)

<img src="docs/anh/demo.webp" width="270" alt="Ảnh động trên điện thoại: gõ “rau nào nhiều sắt”, xem bảng thực phẩm nhiều sắt, mở một món nấu từng bước, lưu vào Món của tôi, rồi lọc món cho người tiểu đường" />

<sub>Bản 0.1.17 chạy trên khung điện thoại, đăng nhập bằng tài khoản giả, ghép từ ảnh chụp từng bước ngày 01/01/2027.</sub>

</div>

> [!IMPORTANT]
> Thông tin trên QHealth chỉ để tham khảo, không thay thế chẩn đoán, chỉ định hay đơn thuốc của bác sĩ.
>
> Repo này công khai: **không bao giờ** đưa đơn thuốc thật, tệp vault hay khóa pepper vào đây.

## ✨ Dùng để làm gì

| | |
|---|---|
| 🔎 **Hỏi như nói chuyện** | Gõ "rau nào nhiều sắt", "cao huyết áp" hay "40 tuổi cần khám gì", có dấu hoặc không dấu. |
| 🎂 **Bao nhiêu tuổi, cần làm gì** | Tiêm chủng, khám định kỳ, tầm soát, ăn uống cho từng giai đoạn, lọc theo nam hoặc nữ. |
| 🥬 **Ăn gì để đủ chất** | Nhu cầu từng chất theo tuổi; xếp hạng thực phẩm theo chất, lọc nhanh theo tên; cách đọc nhãn dinh dưỡng. |
| 🍜 **Món ăn Việt** | Calo, đạm, muối ước tính của một tô phở, đĩa cơm, ổ bánh mì. |
| 👩‍🍳 **Nấu ăn** | Có ngay ở menu chính và trang chủ. Công thức từng bước có ảnh thật và hình động, thời gian, mức lửa, dấu hiệu đạt và mẹo, calo từng nguyên liệu, đổi số phần, chế độ **Nấu từng bước** chữ to, tải cả công thức về trong một ảnh. Có 667 món, lọc theo nhóm, loại bánh, nguyên liệu chính, calo, đạm, muối, món chay. Lọc được món cho người tiểu đường, huyết áp cao, mỡ máu cao, gút, có ghi mức nào đạt, mức nào vượt. Theo kênh YouTube [Diễm Nauy](https://www.youtube.com/@Di%E1%BB%85mNauy). |
| 🩺 **Bệnh thường gặp** | Ăn gì khi bị tiểu đường, huyết áp cao, mỡ máu, gan nhiễm mỡ, gút; dấu hiệu nguy hiểm của sốt xuất huyết, tay chân miệng. |
| 🚑 **Khẩn cấp và sơ cứu** | Gõ "dấu hiệu đột quỵ" hay "hóc dị vật" thì nút gọi 115, 113 và cách sơ cứu hiện lên đầu. |
| 💊 **Hiểu thuốc trong nhà** | Phần an toàn nằm trên cùng. Trang thuốc không ghi liều dùng. Mục này chỉ mở cho người được bật quyền, trừ paracetamol, ibuprofen, aspirin và oresol. |
| ⚖️ **Tính BMI** | Theo thang của Bộ Y tế cho người lớn, có vòng eo. |
| 🔒 **Đơn thuốc riêng** | Mã hóa trên máy chủ. Đăng nhập bằng tài khoản được bật quyền là xem được ngay, tự ẩn khi lâu không dùng. |
| ❤️ **Món của tôi** | Đăng nhập bằng tài khoản QHome rồi bấm tim: món lưu ở máy tính thì điện thoại cũng có. Tải về hoặc xóa hết lúc nào cũng được. Chỉ lưu món ăn, không lưu thuốc hay bệnh. Có từ bản 0.1.14. |
| 🌗 **Sáng tối theo mặt trời** | Sáng ban ngày, tối ban đêm theo giờ mặt trời ở TP.HCM, không hỏi vị trí. Công tắc ba nấc: tự động, sáng, tối. Chọn một lần, các trang QHome khác theo cùng. |
| 🔠 **Chữ to** | Một nút ở đầu trang (trên điện thoại nằm trong Cài đặt), nhớ cho lần sau và cho các trang QHome khác. |
| 🖥️ **Vừa mọi màn hình** | Điện thoại một cột, lề gọn. Màn 1080p và 2K có thêm mục lục, nguồn và trang cùng nhóm bên cạnh, bảng chia nhiều cột. |

## 🧠 Kỹ thuật nổi bật

| Bài toán | Cách làm | Kết quả đo được | Mã nguồn |
|---|---|---|---|
| 🔎 **Hiểu câu hỏi đời thường, không cần AI** | Tự viết bộ xếp hạng: từ hiếm và từ ở tiêu đề nặng điểm hơn, đổi cách nói thường ngày sang từ trong trang, nhận ra tuổi trong câu | Trang đúng nằm trong 3 kết quả đầu ở 216/216 câu thử (Việt 105, Anh 58, Nhật 53; Anh và Nhật nay tạm ẩn) ¹ | [`search.rs`](crates/qhealth-content/src/search.rs) |
| 🧒 **Tìm kiếm không gợi ý nguy hiểm** | Thuốc không dành cho trẻ em bị loại khỏi kết quả khi câu hỏi nói về trẻ, trừ khi hỏi đúng tên thuốc | Có test: hỏi trẻ bị sốt thì không ra aspirin | [`search_questions.rs`](crates/qhealth-content/tests/search_questions.rs) |
| 🔐 **Lấy được tệp đơn thuốc cũng không đọc được** | Tệp mã hóa XChaCha20-Poly1305 bằng khóa 256 bit của máy chủ, cất ở nơi khác với tệp; quyền xem được hỏi lại ở mỗi lần mở trang | Có test: sai khóa hoặc tệp bị sửa một ký tự là không mở; tài khoản chưa bật quyền chỉ thấy trang báo | [`envelope.rs`](crates/qhealth-vault/src/envelope.rs), [`gate.rs`](crates/qhealth/src/gate.rs) |
| 🌏 **Bật, ẩn một thứ tiếng ở một chỗ** | Bản dịch gắn với đúng câu tiếng Việt gốc; thứ tiếng đang bật mà thiếu bản dịch là báo lỗi | Anh và Nhật đang ẩn (`Lang::SHOWN`): địa chỉ `/en`, `/ja` dẫn về trang tiếng Việt | [`i18n.rs`](crates/qhealth-content/src/i18n.rs) |
| ⚡ **Mở là thấy** | Máy chủ dựng sẵn HTML; nội dung nằm trong file chạy, ảnh món ăn trong thư mục `recipes/` kế bên, không cần cơ sở dữ liệu; không dùng framework giao diện | Trang chủ lần đầu tải 37 KB (HTML, CSS, JS đã nén gzip, chưa kể ảnh món); máy chủ trả trong 0,5 ms (p95) ² | [`app.rs`](crates/qhealth/src/app.rs), [`app.js`](web/js/app.js) |
| 🛡️ **Ít chỗ để tấn công** | CSP không cho script hay style nội dòng; cấm `unsafe` trong mã Rust của repo; video chỉ gọi YouTube sau khi bấm | Mở trang không gọi máy chủ nào khác | [`app.rs`](crates/qhealth/src/app.rs), [`Cargo.toml`](Cargo.toml) |

<sub>Đo ngày 22/12/2026, bản build release 0.1.0, trên máy ảo 4 nhân, gọi ngay trong máy nên chưa tính đường mạng. ¹ Câu hỏi và đáp án do Claude soạn, chưa phải câu hỏi thật của người dùng. ² Đo lại ngày 30/12/2026 với mã trên nhánh chính sau bản 0.1.13, 1.000 lần gọi trang chủ liên tiếp.</sub>

```mermaid
flowchart LR
    C["📚 content/<br/>TOML, Markdown, nguồn"] -->|"qhealth check<br/>rồi biên dịch"| S["🦀 qhealth<br/>một file chạy"]
    V["🔒 Tệp đơn thuốc<br/>đã mã hóa, ngoài repo"] -->|"khóa máy chủ"| S
    S -->|"HTML dựng sẵn"| B["📱 Trình duyệt"]
```

## 🚦 Trạng thái

| Mục | Hiện tại (ngày 01/01/2027) |
|---|---|
| Giai đoạn | Đang chạy ở [health.qhome.cloud](https://health.qhome.cloud) bản [0.1.16](https://github.com/mquan1192/qhealth/releases/tag/v0.1.16) (cài 01/01/2027). Bản 0.1.17 (đầu trang chung của các trang QHome) chờ cài. Phiên bản đang chạy ghi ở chân trang |
| Đã có | 38 chất dinh dưỡng, 239 thực phẩm, 667 công thức nấu ăn, 30 món ăn Việt, 11 trang bệnh thường gặp, 3 trang hỏi đáp, kiểm chứng lời đồn và cách lọc món theo bệnh, 10 giai đoạn tuổi, 25 thuốc, 20 thực phẩm chức năng, 10 hướng dẫn, trang khẩn cấp và sơ cứu, 7 kênh bác sĩ, 484 nguồn |
| Tạm ẩn | Tiếng Anh, tiếng Nhật (từ bản 0.1.6). Nội dung mới chỉ cần tiếng Việt |
| Chưa có | Dùng khi mất mạng |

Việc còn mở: [`docs/STATUS.md`](docs/STATUS.md). Việc đã làm: [`docs/HISTORY.md`](docs/HISTORY.md).

## 📸 Ảnh

| | |
|---|---|
| <img src="docs/anh/trang-chu-sang.webp" alt="Trang chủ giao diện sáng trên máy bàn" /><br/>Trang chủ, giao diện sáng | <img src="docs/anh/trang-chu-toi.webp" alt="Trang chủ giao diện tối trên máy bàn" /><br/>Trang chủ, giao diện tối |
| <img src="docs/anh/thuc-pham.webp" alt="Bảng thực phẩm xếp theo lượng sắt" /><br/>Thực phẩm xếp theo lượng sắt | <img src="docs/anh/don-thuoc.webp" alt="Khu đơn thuốc đã mở, dữ liệu giả" /><br/>Khu đơn thuốc sau khi đăng nhập, dữ liệu giả |

## 🚀 Chạy thử

Cần [rustup](https://rustup.rs/); phiên bản trình biên dịch đã ghim trong [`rust-toolchain.toml`](rust-toolchain.toml).

```sh
cargo run -p qhealth -- serve   # mở http://127.0.0.1:8095 thấy trang chủ là đạt
```

Khu đơn thuốc cần thêm cấu hình và tệp mã hóa: xem [`04-VAULT.md`](docs/brief/04-VAULT.md), dùng dữ liệu giả trong [`vault-sample.toml`](config/example/vault-sample.toml).

## 🛠️ Vận hành

| Việc | Lệnh hoặc nơi xem |
|---|---|
| Cài, cập nhật, quay lại bản cũ | [`deploy/README.md`](deploy/README.md) |
| Log | `journalctl -u qhealth` |
| Kiểm sống | `/healthz` trả `ok` |
| Cấu hình | [`config/example/qhealth.toml`](config/example/qhealth.toml) |
| Tạo, sửa tệp đơn thuốc | `qhealth vault seal`, `qhealth vault open` |
| Cấu hình đăng nhập (mục thuốc, đơn thuốc, món yêu thích) | `QID_…`, `QHEALTH_GUEST_LOGIN` trong `health.env`, xem [`deploy/README.md`](deploy/README.md) |

## 📁 Cấu trúc

| Đường dẫn | Là gì |
|---|---|
| `crates/qhealth` | Máy chủ, các trang, dòng lệnh |
| `crates/qhealth-content` | Mô hình nội dung, kiểm tra, tìm kiếm, bản dịch |
| `crates/qhealth-vault` | Mã hóa đơn thuốc |
| `vendor/qid-client` | Thư viện đăng nhập chung của QHome, chép từ repo khác, không sửa ở đây |
| `content/` | Nội dung kèm nguồn; bản dịch ở `content/i18n/` |
| `web/` | Khung trang, CSS, JavaScript |
| `docs/` | Mục tiêu, kiến trúc, nghiên cứu, kết quả rà soát |

## ✅ Kiểm trước khi merge

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p qhealth --locked -- check   # nguồn của toàn bộ nội dung, bản dịch của thứ tiếng đang bật
```

## 📚 Tài liệu

| Bạn cần | Xem |
|---|---|
| Mục tiêu và nguyên tắc | [`docs/brief/01-VISION.md`](docs/brief/01-VISION.md) |
| Quy tắc nội dung và nguồn | [`docs/brief/02-CONTENT.md`](docs/brief/02-CONTENT.md) |
| Kiến trúc | [`docs/brief/03-ARCHITECTURE.md`](docs/brief/03-ARCHITECTURE.md) |
| Bảo mật khu đơn thuốc | [`docs/brief/04-VAULT.md`](docs/brief/04-VAULT.md) |
| Đăng nhập và món yêu thích | [`docs/brief/06-ACCOUNT.md`](docs/brief/06-ACCOUNT.md) |
| Cách viết thống nhất các từ | [`docs/brief/07-WORDS.md`](docs/brief/07-WORDS.md) |
| Vì sao làm như vậy | [`docs/DECISIONS.md`](docs/DECISIONS.md) |
| Quy tắc cho Claude | [`CLAUDE.md`](CLAUDE.md) |

## ⚠️ Giới hạn

- Bản tiếng Anh và tiếng Nhật đang ẩn, do Claude dịch, chưa có người có chuyên môn y khoa đọc lại và có thể cũ hơn bản tiếng Việt.
- Bảng nhu cầu dinh dưỡng theo tuổi là bản 2016, chưa đối chiếu với sách in; bản 2026 mới có các con số Viện Dinh dưỡng đã nêu trên trang của Viện;
  số liệu thực phẩm chủ yếu lấy từ dữ liệu của Bộ Nông nghiệp Mỹ (USDA).
- Đã thử trên Chromium, Firefox và WebKitGTK (cùng lõi với Safari) trên Linux; chưa thử trên iPhone, máy Mac và điện thoại Android thật.
- Đăng nhập mới thử với nơi đăng nhập giả, chưa thử với tài khoản thật.
- Khóa mục thuốc chỉ để người lạ khỏi xem trên web; nội dung thuốc vẫn đọc được trong repo công khai này. Chưa cấu hình đăng nhập trên máy chủ thì mục thuốc và đơn thuốc đóng.
- Đơn thuốc không còn mã PIN: ai dùng được tài khoản đã bật quyền, hoặc điện thoại đang đăng nhập, là xem được.
- Lịch tiêm chủng theo tuổi lấy từ Thông tư 52/2025; chưa đọc được hướng dẫn lịch tiêm mới của Cục Phòng bệnh.
- Trang khẩn cấp và sơ cứu do Claude soạn từ nguồn ghi ở cuối trang, chưa có người ngành y đọc duyệt.
- Bộ lọc món theo bệnh dùng mức cho từng món do QHealth tự chia từ hướng dẫn cho cả ngày, số liệu là ước tính, chưa có người ngành y đọc duyệt.
- Calo của công thức nấu ăn là ước tính; vài lượng kênh không ghi do QHealth tự ước lượng, có dấu ≈.

## 📄 Giấy phép

Mã nguồn: Apache-2.0, xem [LICENSE](LICENSE). Hai phần không theo giấy phép này:

- Ảnh trong `web/recipes/` cắt từ video của kênh [Diễm Nauy](https://www.youtube.com/@Di%E1%BB%85mNauy), thuộc về chủ kênh, dùng ở đây với sự đồng ý của chủ kênh. Muốn dùng lại, hãy hỏi chủ kênh.
- Phông chữ Be Vietnam Pro trong `crates/qhealth/fonts/` theo SIL Open Font License 1.1 (đã rút gọn và thêm dấu ≈).
