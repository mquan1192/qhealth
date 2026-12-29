# qvideo: đọc video nấu ăn trên máy nhà

Chương trình đọc file video có sẵn trên máy rồi ghi ra lời thoại, ảnh từng bước và nguyên liệu, để viết công thức cho mục Nấu ăn mà không phải xem cả video. Chương trình không tải gì từ YouTube.

## Xin chị Diễm những gì

1. **File video gốc.** Cách gọn nhất là [Google Takeout](https://support.google.com/youtube/answer/56100) của kênh: chọn YouTube, phần video. Theo [tài liệu của Google](https://developers.google.com/data-portability/schema-reference/youtube), bảng thông tin video trong đó có cả mô tả, là chỗ ghi gam và mililít. Nên đặt ngôn ngữ tài khoản Google là tiếng Anh trước khi xuất, vì chương trình tìm cột theo tên tiếng Anh.
2. **File phụ đề** (`.srt` hoặc `.vtt`), nếu chị có. Không có thì Whisper trên máy sẽ nghe.

Thử trước với vài video là đủ, không cần chờ cả kênh.

## Cài một lần (Windows)

Để `qvideo.exe`, `cai-dat.ps1` và `danh-sach-video.csv` trong một thư mục, mở PowerShell tại đó:

```powershell
powershell -ExecutionPolicy Bypass -File cai-dat.ps1
.\qvideo.exe tao
.\qvideo.exe kiem
```

`cai-dat.ps1` tải FFmpeg, whisper.cpp và mô hình nghe vào thư mục con `cong-cu`, có so SHA-256. Có card NVIDIA (đã thử với RTX 3070 Ti, 8 GB) thì lấy bản CUDA và mô hình lớn `large-v3` khoảng 3 GB; không có card thì lấy bản CPU và mô hình rút gọn. `kiem` báo còn thiếu gì.

Việc đọc và nén video cũng giao cho card; card báo lỗi thì chương trình tự làm bằng CPU. Nghe chậm quá thì chạy lại `cai-dat.ps1 -MoHinh large-v3-turbo-q5_0`, rồi ghi file mô hình đó vào dòng `mo_hinh` của `qvideo.toml`.

Tự dựng từ mã nguồn: `cargo build --release -p qhealth-video`, file chạy là `target/release/qvideo`.

## Mỗi lần có video mới

Chép video vào thư mục `video` (thư mục con cũng được, Takeout giải nén ra để nguyên), rồi:

```powershell
.\qvideo.exe ghep        # file nào là video nào
.\qvideo.exe chay        # xử lý tất cả
.\qvideo.exe chay --chi 12-mon.csv      # chỉ các video có link trong file này
```

- File được ghép theo mã video trong tên (mã đặt trong ngoặc vuông như `Tên món [mã video].mp4` thì không cần có trong danh sách), hoặc theo tên cộng độ dài. File nào chưa chắc thì chương trình không đoán: ghi `tên file,mã video` vào `ghep-tay.csv` rồi chạy lại.
- Tắt giữa chừng không sao. Chạy lại thì video đã xong chỉ mất vài giây; thêm phụ đề hay mô tả sau cũng được nhận. `--lam-lai` để làm lại từ đầu.

## Kết quả

Mỗi video một thư mục `ket-qua/<mã video>/`:

| File | Nội dung |
|---|---|
| `mo-ta.txt` | Danh sách nguyên liệu, chỉ phần tiếng Việt |
| `phu-de.txt` | Lời nói, mỗi câu một dòng, đầu dòng là phút:giây |
| `tong-hop.webp` | 42 hình rõ nhất trải đều cả video, góc hình ghi số giây. Video ít lời nói có thêm `tong-hop-2.webp` |
| `nguyen-lieu.toml` | Khối `[[recipe.parts]]` dựng sẵn, kèm calo và muối tạm tính |
| `video.mp4` | Bản nhỏ 800 × 450 không tiếng, để xem đoạn và cắt ảnh khi không có file gốc |
| `thong-tin.json`, `goc/` | Nguồn của từng phần, mô tả đầy đủ, bản nghe của Whisper |

`ket-qua/tong-ket.csv` liệt kê mọi video đã làm, `ket-qua/ghep-file.csv` cho biết file nào ghép với video nào.

Soi kỹ một đoạn và cắt ảnh cho trang món:

```powershell
.\qvideo.exe xem 2Z03XJ3ezzI 60-120
.\qvideo.exe cat 2Z03XJ3ezzI bo-tai-chanh xong=436 b1=46 b2b=112
```

Lệnh `cat` ghi vào `ket-qua/<mã>/anh/`: ảnh 800 × 450, ảnh `nho` 480 × 270 cắt từ `xong`, và ảnh ghép `soat` để xem lại, không đưa lên trang. Hai lệnh này chạy được ở máy khác chỉ có FFmpeg và thư mục `ket-qua`.

## Người viết món phải soát

- `food` là đoán theo tên. Lượng kênh không ghi thì để trống, không tự điền.
- Whisper có thể nghe sai con số và tên riêng; gam lấy theo mô tả.
- Calo tạm tính bỏ qua mục không có gam, danh sách nằm ở dòng "Chưa tính".
- Thư mục `video` và `ket-qua` không đưa vào repo.
