# Voice Over Studio

App máy tính đọc kịch bản video thành giọng thuyết minh, có giọng miền Bắc, miền Nam và tiếng Anh, chạy ngay trên máy bạn.

**[Tải bản mới nhất](https://github.com/tongducminh/voice-over-studio-releases/releases/latest)**

| Máy của bạn | Tệp cần tải |
|---|---|
| Mac dùng chip Apple (M1 trở lên), macOS 14 trở lên | tệp có đuôi `-mac.dmg` |
| Windows 10 hoặc 11, 64-bit | tệp có đuôi `-windows-setup.exe` |

Lần đầu mở app, bấm tải bộ giọng ngay trong app. Từ đó về sau app đọc được cả khi không có mạng, và tự báo khi có bản mới.

## Mở lần đầu

App chưa mua chứng nhận của Apple và Microsoft, nên máy sẽ hỏi lại một lần. Chỉ làm theo các bước này với tệp tải từ trang trên.

- **Mac:** mở tệp vừa tải, kéo app vào thư mục Applications rồi mở. Khi máy báo không mở được, bấm Xong, vào Cài đặt hệ thống > Quyền riêng tư & Bảo mật, kéo xuống và bấm Vẫn mở. Trong cửa sổ cài đặt có tệp hướng dẫn ghi từng bước.
- **Windows:** khi hiện bảng xanh "Windows protected your PC", bấm More info rồi Run anyway.

## Khi dùng giọng

- Chỉ nhân bản giọng của bạn, hoặc của người đã đồng ý.
- Khi đăng video, hãy ghi rõ giọng đọc do máy tạo. Giấy phép của bộ giọng tiếng Anh Supertonic yêu cầu điều này.

## Phần mềm của người khác

App dùng nhiều phần mềm và bộ giọng nguồn mở. Danh sách và giấy phép nằm trong app, menu Trợ giúp > Giấy phép phần mềm, và ở tệp [third-party-licenses.txt](third-party-licenses.txt).

LAME, phần ghi tệp MP3, theo giấy phép LGPL và là một thư viện riêng cạnh app. Mã nguồn của thư viện đó ở thư mục [mp3-library](mp3-library). Muốn thay bằng bản của bạn: chạy `cargo build --release` trong thư mục ấy, rồi chép đè lên `Contents/Frameworks/libvos_mp3.dylib` trong app Mac, hoặc `vos_mp3.dll` trong thư mục cài đặt trên Windows. Trên Mac, sau khi thay cần ký lại bằng `codesign --force --deep -s - "/Applications/Voice Over Studio.app"`.
