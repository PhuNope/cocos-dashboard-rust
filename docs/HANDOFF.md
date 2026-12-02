# Handoff

Đọc file này, rồi `docs/DEVELOPMENT_PLAN.md`, `AGENTS.md`, `docs/REPOS.md`.
Cuối mỗi phiên đẩy code: entry mới trên cùng trong *Log*.

## State (2026-12-03)

- Repo: [cocos-dashboard-rust](https://github.com/PhuNope/cocos-dashboard-rust). Build từ source chỉ khi editor được clone cạnh thư mục này với tên `app` (`cocos-shared = { path = "../app/cocos-shared" }`). Đó là layout dev, không phải cách cài của người dùng.
- Người dùng chỉ tải Dashboard. Dashboard lấy editor bằng một trong ba nguồn: bản Release `v*`, git `main` của `cocos-editor-rust`, hoặc folder custom. Chi tiết: phase D0 trong `docs/DEVELOPMENT_PLAN.md`.
- Layer: `model.rs` ← `service.rs` qua `ports.rs` ← `infra.rs` + `ui.rs`.
- Đã có: project list, template, engine catalog, `editor_path`, mở editor bằng `EditorArgs`, double-click, trash, menu.
- Chưa có: `ManagedEditor`, màn ba nguồn, tải release, clone git. Danh sách release sẽ trống đến khi chủ repo tạo tag.
- Workflow: push `main`. Tag và release chỉ khi chủ repo chốt.
- Phiên này chỉ sửa docs.

## Phiên này đã làm

- Viết lại plan: D0 là cửa vào (release / git latest / folder custom). D1 không còn một ô path riêng. Engine không nằm trong bước tải editor.

## Chưa kiểm chứng

- Double-click và nút trash trên máy thật.
- Path `dlltool` trong `.cargo/config.toml` là máy Windows cũ.
- Chưa có code D0, chưa chạy tải GitHub hay git.

## Việc kế

1. D0.1–D0.4. Fake port cho HTTP và git. Không spawn editor trong unit test.
2. Chưa làm tag project (D2) trước khi D0 xong.

## Bẫy

- Emoji glyph ra ô vuông. Dùng `kebab_menu` và `trash_button`.
- Double-click cả hàng mà nút con vẫn bấm được: `ui.scope_builder(UiBuilder::new().sense(Sense::click()), ...)`.
- Không depend crate editor. Đổi contract thì đợi repo editor đẩy trước.
- Không sửa `engine-features` ở repo engine; source nằm ở `app/cocos-shared/engine-features/`.
- `editor_path` cũ phải vẫn deserialize. Đừng đổi tên field đó.
- Git latest không được tự `cargo build` nếu user chưa bấm Build.

## Log

- 2026-12-03 — Plan D0: user chỉ tải Dashboard; editor từ release, git main, hoặc folder. Không đổi Rust.
- 2026-12-03 — Thêm development plan + handoff. Không đổi Rust.
