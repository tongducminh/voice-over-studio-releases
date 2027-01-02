# Voice Over Studio

App máy tính đọc kịch bản video thành giọng thuyết minh. / A desktop app that turns video scripts into voice-overs.

**[Tải bản mới nhất / Download the latest version](https://github.com/tongducminh/voice-over-studio-releases/releases/latest)**

[Tiếng Việt](#tiếng-việt) · [English](#english)

## Tiếng Việt

Dán chữ hoặc mở tệp Word, TXT, Markdown, SRT, chọn giọng, rồi xuất ra WAV hoặc MP3 kèm phụ đề. Chưa có kịch bản thì đưa bản ghi, video vào hoặc nói vào micro, app chép lời thành kịch bản. Có giọng miền Bắc, miền Nam và tiếng Anh, chạy ngay trên máy bạn.

| Máy của bạn | Tệp cần tải |
|---|---|
| Mac dùng chip Apple (M1 trở lên), macOS 14 trở lên | tệp có đuôi `-mac.dmg` |
| Windows 10 hoặc 11, 64-bit | tệp có đuôi `-windows-setup.exe` |

Mỗi bản chỉ cần tải một tệp. `.app.tar.gz` và `latest.json` là để app tự cập nhật, bạn không cần tải.

### Cài trên Mac

Mở tệp `.dmg` vừa tải, kéo **Voice Over Studio** vào thư mục **Applications**. App chưa được Apple xác minh, nên lần mở đầu tiên macOS sẽ chặn:

1. Nhấp đúp **Voice Over Studio** trong Applications. Khi macOS báo không mở được, bấm **Done** (Xong), đừng bấm Move to Trash.
2. Mở **System Settings** (Cài đặt hệ thống) > **Privacy & Security** (Quyền riêng tư & Bảo mật), kéo xuống mục **Security** (Bảo mật).
3. Bấm **Open Anyway** (Vẫn mở) cạnh dòng báo Voice Over Studio bị chặn, nhập mật khẩu máy, rồi bấm **Open** (Mở).

Chỉ làm một lần. Không thấy nút Open Anyway, hoặc macOS báo app "bị hỏng", thì xem tệp hướng dẫn nằm ngay trong cửa sổ cài đặt.

### Cài trên Windows

App chưa có chữ ký số được Microsoft công nhận, nên khi mở tệp vừa tải, Windows hiện bảng **Windows protected your PC**:

1. Bấm dòng chữ **More info** dưới lời cảnh báo.

   ![Bảng Windows protected your PC, bấm More info](images/windows-smartscreen-1.png)

2. Kiểm tra đúng tên tệp `Voice-Over-Studio-<phiên bản>-windows-setup.exe`, rồi bấm **Run anyway**.

   ![Bấm Run anyway để cài](images/windows-smartscreen-2.png)

3. Làm theo trình cài đặt, xong thì mở app.

Chỉ làm một lần khi cài lần đầu. Chỉ làm theo các bước này với tệp tải từ trang này.

### Lần đầu mở app

App dẫn bạn qua năm bước, bước nào cũng để sau được: chọn ngôn ngữ, tải giọng đọc, chọn nơi lưu tệp xuất ra, bật thông báo và kết nối dịch vụ AI. Bước cuối không bắt buộc, gồm hai việc riêng: AI hỗ trợ viết kịch bản (sửa chữ, viết lại) và AI lồng tiếng (thêm giọng đọc). Sau đó app chỉ vào từng nút để bạn làm kịch bản đầu tiên. Muốn xem lại, mở menu **Trợ giúp > Thiết lập ban đầu**.

- **Nên tải gì:** làm video tiếng Việt thì tải bộ giọng tiếng Việt, khoảng 400 MB. Làm video tiếng Anh thì tải bộ Kokoro, khoảng 330 MB. Tải một lần, sau đó đọc được cả khi không có mạng. Trong lúc tải bạn cứ dùng app: tiến độ hiện ở mục **Đang tải**, cột ngoài cùng bên trái. Tắt app giữa chừng thì lần mở sau app tải tiếp.
- **Khi máy hỏi quyền:** macOS có thể hỏi quyền gửi thông báo, vào thư mục bạn chọn để lưu tệp, hoặc dùng micro khi bạn thu mẫu giọng hay thu lời nói để chép thành kịch bản. Bấm **Allow** (Cho phép).
- **Bản mới:** app tự xem mỗi ngày và chỉ cài khi bạn bấm cập nhật.

### Khi dùng giọng

- Chỉ nhân bản giọng của bạn, hoặc của người đã đồng ý.
- Khi đăng video, hãy ghi rõ giọng đọc do máy tạo. Giấy phép của bộ giọng tiếng Anh Supertonic yêu cầu điều này.

## English

Paste text or open a Word, TXT, Markdown or SRT file, choose a voice, and export WAV or MP3 with subtitles. No script yet? Add a recording or video, or speak into the microphone, and the app turns it into one. Northern and southern Vietnamese voices and English voices run right on your computer.

| Your computer | File to download |
|---|---|
| Mac with an Apple chip (M1 or later), macOS 14 or later | the file ending in `-mac.dmg` |
| Windows 10 or 11, 64-bit | the file ending in `-windows-setup.exe` |

You only need one file. `.app.tar.gz` and `latest.json` are for the app's own updates.

### Installing on a Mac

Open the `.dmg` and drag **Voice Over Studio** into **Applications**. The app is not verified by Apple, so macOS blocks the first launch:

1. Double-click **Voice Over Studio** in Applications. When macOS says it can't be opened, click **Done**, not Move to Trash.
2. Open **System Settings** > **Privacy & Security** and scroll down to **Security**.
3. Click **Open Anyway** next to the message about Voice Over Studio, enter your Mac password, then click **Open**.

You only do this once. If there is no Open Anyway button, or macOS says the app is damaged, see the guide inside the installer window.

### Installing on Windows

The app does not have a digital signature that Microsoft recognizes, so Windows shows **Windows protected your PC** when you open the file:

1. Click **More info** under the warning.

   ![The Windows protected your PC warning, click More info](images/windows-smartscreen-1.png)

2. Check that the file name is `Voice-Over-Studio-<version>-windows-setup.exe`, then click **Run anyway**.

   ![Click Run anyway to install](images/windows-smartscreen-2.png)

3. Follow the installer, then open the app.

You only do this for the first install. Follow these steps only for files downloaded from this page.

### Opening the app for the first time

The app takes you through five steps, and you can leave any of them for later: language, voices, where exports go, notifications and AI services. The last one is optional and covers two separate jobs: AI scriptwriting (fixing and rewriting text) and AI voice-over (more voices). Then it points at each button you need for your first script. To see this again, choose **Help > Getting Started**.

- **What to download:** the Vietnamese voices (about 400 MB) for videos in Vietnamese, or Kokoro (about 330 MB) for videos in English. Each downloads once and then works offline. Keep using the app meanwhile: the progress is under **Downloads** in the bar on the far left. If you quit, the rest downloads the next time you open the app.
- **When macOS asks for permission:** it may ask about notifications, the folder you chose for exports, or the microphone when you record a voice sample or speak a script. Click **Allow**.
- **New versions:** the app checks every day and installs one only when you click to update.

### Using voices

- Clone only your own voice, or the voice of someone who agreed to it.
- When you publish a video, say that the voice is computer-generated. The licence of the Supertonic English voices requires it.

## Phần mềm của người khác / Third-party software

App dùng nhiều phần mềm và bộ giọng nguồn mở. Danh sách và giấy phép nằm trong app, menu Trợ giúp > Giấy phép phần mềm, và ở tệp [third-party-licenses.txt](third-party-licenses.txt). / The app uses open-source software and voices. The list and licences are in the app under Help, and in that file.

LAME, phần ghi tệp MP3, theo giấy phép LGPL và là một thư viện riêng cạnh app. Mã nguồn của thư viện đó ở thư mục [mp3-library](mp3-library). Muốn thay bằng bản của bạn: chạy `cargo build --release` trong thư mục ấy, rồi chép đè lên `Contents/Frameworks/libvos_mp3.dylib` trong app Mac, hoặc `vos_mp3.dll` trong thư mục cài đặt trên Windows. Trên Mac, sau khi thay cần ký lại bằng `codesign --force --deep -s - "/Applications/Voice Over Studio.app"`.
