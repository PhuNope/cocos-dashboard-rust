# Handoff

Đọc file này, rồi `docs/DEVELOPMENT_PLAN.md`, `AGENTS.md`, `docs/REPOS.md`.
Cuối mỗi phiên đẩy code: entry mới trên cùng trong *Log*.

## State (2026-12-03)

- Repo: [cocos-dashboard-rust](https://github.com/PhuNope/cocos-dashboard-rust). Build từ source chỉ khi editor được clone cạnh thư mục này với tên `app`.
- D0 đã có code (phiên trước): ba nguồn editor, Open dùng bản active.
- D1.3: `editor_launch_args` trong `infra.rs`. `ProcessEditorLauncher::launch` dùng đúng hàm đó. Test `launch_args_match_editor_contract` so với `EditorArgs::to_args()` và `EditorArgs::parse`, không spawn.
- Git remote và repo release cố định `PhuNope/cocos-editor-rust`. Không tự tag.
- Engine từ git: nút "Get engine (git main)" clone/pull `PhuNope/cc-engine-custom` vào `config_dir()/editors/engine-main`, đăng ký làm custom engine và đặt làm default nếu chưa có.
- Chưa có GitHub Release, nên Download hiện danh sách trống cho đến khi chủ repo chốt tag.
- Workflow: push `main`. Tag và release chỉ khi chủ repo chốt.

## Phiên này đã làm

- G0: CI Windows MSVC/Linux X11 probe, exact Rust 1.100.1, pinned sibling Editor checkout bc15677, locked tests/debug build. Move hardcoded GNU dlltool to local config. No lockfile modification or release. Dashboard CI results pending at creation.

- D6.1: update_model/service/infra tách riêng EditorInstaller, async curl GitHub releases/latest của dashboard (5s connect/15s total, 1 MiB cap), numeric stable vX.Y.Z, draft/prerelease/invalid tag bỏ qua. Popup changelog, Update mở URL official dựng từ tag đã validate, Later/close dismiss phiên, manual Check for updates. 404 không release, network lỗi non-blocking, screenshot skip. 5 tests fake/parse/version thêm, chưa chạy.

- Đối chiếu HEAD cũ thiếu nút UI: đã thêm Get / update engine (git main), worker `start_engine_git` trên `EditorInstaller`, `install_engine_from_git` + `finish_engine_from_git` ở service. Spinner, lỗi, chống chạy trùng; chỉ lưu catalog sau thành công, cập nhật metadata khi pull, giữ default đã chọn. Kiểm tra origin/main trước pull. Hai unit test registry chưa chạy.
- D1.3: tách args spawn và test chuỗi `--project`, `--engine`, `--from-dashboard`. Test `launch_args_match_editor_contract` pass.
- Sửa vài chỗ Dashboard không typecheck được (chưa từng compile trên Linux vì `winit` thiếu cfg): `git_ok` nhận `&mut Command`; `self.report(self.svc...)` tách biến; nhánh `match` editor cùng kiểu `()`.

## Chưa kiểm chứng

- D6.1 chưa Cargo build/test/UI; sandbox thiếu Cargo/Rustc và GitHub DNS trực tiếp. GitHub connector xác nhận dashboard releases rỗng tại thời điểm làm. Update hiện browser handoff để tải/thay thủ công, chưa download/replace/restart tự động; chưa có OS/arch + checksum/signature release contract. D6.2 cần verified helper/rollback. Không claim auto-install. Tag ổn định vX.Y.Z (hoặc X.Y.Z), CARGO_PKG_VERSION phải khớp release version khi đóng gói.

- UI thật: curl / git / cargo, double-click, trash, nút Get / update engine (git main). Cần thử clone lần đầu, pull, lỗi git, restart, và update metadata. Sandbox phiên này không có Cargo/network trực tiếp; chưa chạy build/test hoặc screenshot.
- `cargo test` đầy đủ của editor (crate đó link `eframe`). Test trong Dashboard đã chạy được trên sandbox này sau khi bật tạm feature `x11` của `winit` (không commit thay đổi đó).

## Việc kế

- Inspect Verify dashboard (G0) jobs; fix actual lock/compile failures before acceptance. D6.1 tests and D0/D4 UI still need verification, D6.2 remains planned.

1. Chưa làm tag project (D2) trước khi D0 được chạy trên UI thật.
2. Nghiệm thu D4.4 (engine git chủ động, không thuộc D0). Không tự npm install/build engine.
3. Không tự tag editor.

## Bẫy

- Emoji glyph ra ô vuông. Dùng `kebab_menu` và `trash_button`.
- Double-click cả hàng mà nút con vẫn bấm được: `ui.scope_builder(UiBuilder::new().sense(Sense::click()), ...)`.
- Không depend crate editor. Đổi contract thì đợi repo editor đẩy trước.
- `editor_path` cũ phải vẫn deserialize.
- Git latest không tự `cargo build`. Nút Build chỉ chạy sau khi checkout đã có `.git`, và chỉ khi có `cargo`.
- `GitHubEditorInstaller` cần `curl` và `git` trên PATH.
- Test D1.3 không được `Command::spawn`. Sửa args thì sửa `editor_launch_args`, không copy chuỗi trong `launch`.

## Log

- 2026-12-03 — G0 Dashboard CI baseline and portable config, pending actual run, no tag.

- 2026-12-03 — D6.1 startup update check + consent popup, browser handoff, 5 unit tests chưa chạy; không tag.

- 2026-12-03 — Nối UI tải/cập nhật engine Git còn thiếu, worker không khóa UI, kiểm tra checkout, 2 unit test chưa chạy; cập nhật plan/README. Không tag.

- 2026-12-03 — Engine từ git: nút Get engine (git main) clone/pull cc-engine-custom.
- 2026-12-03 — D1.3: test args launch khớp `EditorArgs`, không spawn.
- 2026-12-03 — D0: cài editor từ release, git main, hoặc folder.
- 2026-12-03 — Plan: user chỉ tải Dashboard trước.
- 2026-12-03 — Thêm development plan + handoff.
