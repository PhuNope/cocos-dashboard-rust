# Handoff

Đọc file này, rồi `docs/DEVELOPMENT_PLAN.md`, `AGENTS.md`, `docs/REPOS.md`.
Cuối mỗi phiên đẩy code: entry mới trên cùng trong *Log*.

## State (2026-12-03)

- Repo: [cocos-dashboard-rust](https://github.com/PhuNope/cocos-dashboard-rust). Build chỉ khi editor được clone cạnh thư mục này với tên `app` (`cocos-shared = { path = "../app/cocos-shared" }`).
- Layer: `model.rs` ← `service.rs` qua `ports.rs` ← `infra.rs` + `ui.rs`.
- Đã có: project list, template, engine catalog, mở editor bằng `EditorArgs`, double-click, trash, menu.
- Chưa có: tag project, báo lỗi thiếu binary rõ ràng, sort theo lần mở, đọc git.
- Workflow: push `main`. Tag và release chỉ khi chủ repo chốt.
- Phiên này chỉ thêm docs.

## Phiên này đã làm

- Thêm `docs/DEVELOPMENT_PLAN.md` (phase D1 → D5).
- Tạo handoff này.

## Chưa kiểm chứng

- Double-click và nút trash trên máy thật (logic đã có test hoặc screenshot ở phiên trước).
- Path `dlltool` trong `.cargo/config.toml` là máy Windows cũ.

## Việc kế

1. D1.1–D1.3: Open thất bại có lỗi trên UI; args khớp `cocos_shared::contract::EditorArgs`; test không spawn process.
2. Không bắt đầu tag/filter trước khi D1 xong.

## Bẫy

- Emoji glyph ra ô vuông. Dùng `kebab_menu` và `trash_button`.
- Double-click cả hàng mà nút con vẫn bấm được: `ui.scope_builder(UiBuilder::new().sense(Sense::click()), ...)`.
- Không depend crate editor. Đổi contract thì đợi repo editor đẩy trước.
- Không sửa `engine-features` ở repo engine; source nằm ở `app/cocos-shared/engine-features/`.

## Log

- 2026-12-03 — Thêm development plan + handoff. Không đổi Rust.
