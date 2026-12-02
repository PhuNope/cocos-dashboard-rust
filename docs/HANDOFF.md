# Handoff

Đọc file này, rồi `docs/DEVELOPMENT_PLAN.md`, `AGENTS.md`, `docs/REPOS.md`.
Cuối mỗi phiên đẩy code: entry mới trên cùng trong *Log*.

## State (2026-12-03)

- Repo: [cocos-dashboard-rust](https://github.com/PhuNope/cocos-dashboard-rust). Build từ source chỉ khi editor được clone cạnh thư mục này với tên `app`.
- D0 đã có code: `EditorOrigin` / `ManagedEditor` trong `model.rs`, port `EditorInstaller`, use case trong `service.rs`, `GitHubEditorInstaller` trong `infra.rs`. UI tab Engines: Download release, Get latest / Build, Use folder.
- `editor_path` cũ vẫn đọc được. Bản active (file còn) thắng. Open khi chưa có editor chuyển sang tab Engines.
- Git remote và repo release cố định `PhuNope/cocos-editor-rust`. Không tự tag.
- Chưa có GitHub Release, nên Download hiện danh sách trống cho đến khi chủ repo chốt tag.
- Workflow: push `main`. Tag và release chỉ khi chủ repo chốt.

## Phiên này đã làm

- D0.1–D0.4: model, ba use case, màn hình, Open dùng bản active.
- Test: JSON cũ, folder custom, release giả, git không có binary thì không đổi editor đang dùng.

## Chưa kiểm chứng

- `cargo test` trên máy không có GTK (link `eframe`). Logic test không mở cửa sổ.
- curl / git / cargo thật (tải release, clone, build) chưa bấm trên UI.
- Double-click và trash trên máy thật.

## Việc kế

1. D1.3: test bắt chuỗi `EditorArgs` nếu chưa đủ (Open đã đi qua `EditorLauncher::launch`).
2. Chưa làm tag project (D2) trước khi D0 được chạy trên UI thật.
3. Không thêm tải engine vào D0.

## Bẫy

- Emoji glyph ra ô vuông. Dùng `kebab_menu` và `trash_button`.
- Double-click cả hàng mà nút con vẫn bấm được: `ui.scope_builder(UiBuilder::new().sense(Sense::click()), ...)`.
- Không depend crate editor. Đổi contract thì đợi repo editor đẩy trước.
- `editor_path` cũ phải vẫn deserialize.
- Git latest không tự `cargo build`. Nút Build chỉ chạy sau khi checkout đã có `.git`, và chỉ khi có `cargo`.
- `GitHubEditorInstaller` cần `curl` và `git` trên PATH.

## Log

- 2026-12-03 — Code D0: release / git main / folder custom. Chưa tag.
- 2026-12-03 — Plan D0: user chỉ tải Dashboard. Không đổi Rust.
- 2026-12-03 — Thêm development plan + handoff. Không đổi Rust.
