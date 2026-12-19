# QHealth

Sổ tay sức khỏe gia đình: chất dinh dưỡng, thực phẩm, việc cần làm theo từng độ tuổi, thuốc và thực phẩm chức năng thường gặp, lời khuyên từ bác sĩ, và khu vực đơn thuốc riêng mở bằng mã PIN 6 số. Mọi thông tin đều ghi nguồn, ưu tiên Bộ Y tế và Viện Dinh dưỡng Quốc gia.

> Thông tin trên QHealth chỉ nhằm tham khảo, không thay thế chẩn đoán, chỉ định hay đơn thuốc của bác sĩ.

## Chạy thử

```sh
cargo run -p qhealth -- serve          # http://127.0.0.1:8095
cargo run -p qhealth -- check          # kiểm tra toàn bộ nội dung
cargo test --workspace
```

Cấu hình mẫu: [`config/example/qhealth.toml`](config/example/qhealth.toml). Khu vực đơn thuốc: [`docs/brief/04-VAULT.md`](docs/brief/04-VAULT.md).

## Cấu trúc

- `crates/qhealth`: server (Axum), trang, lệnh `vault`.
- `crates/qhealth-content`: mô hình nội dung, kiểm tra, tìm kiếm không dấu.
- `crates/qhealth-vault`: mã hoá kho đơn thuốc, bộ đếm chống dò PIN.
- `content/`: nội dung (TOML, Markdown) kèm nguồn. Quy tắc: [`docs/brief/02-CONTENT.md`](docs/brief/02-CONTENT.md).
- `web/`: template, CSS, JS.

Repository này là public: **không bao giờ** đưa đơn thuốc thật, tệp vault hay khoá pepper vào đây.

Giấy phép mã nguồn: Apache-2.0.
