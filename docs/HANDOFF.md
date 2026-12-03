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

- Đối chiếu HEAD cũ thiếu nút UI: đã thêm Get / update engine (git main), worker `start_engine_git` trên `EditorInstaller`, `install_engine_from_git` + `finish_engine_from_git` ở service. Spinner, lỗi, chống chạy trùng; chỉ lưu catalog sau thành công, cập nhật metadata khi pull, giữ default đã chọn. Kiểm tra origin/main trước pull. Hai unit test registry chưa chạy.
- D1.3: tách args spawn và test chuỗi `--project`, `--engine`, `--from-dashboard`. Test `launch_args_match_editor_contract` pass.
- Sửa vài chỗ Dashboard không typecheck được (chưa từng compile trên Linux vì `winit` thiếu cfg): `git_ok` nhận `&mut Command`; `self.report(self.svc...)` tách biến; nhánh `match` editor cùng kiểu `()`.

## Chưa kiểm chứng

- UI thật: curl / git / cargo, double-click, trash, nút Get / update engine (git main). Cần thử clone lần đầu, pull, lỗi git, restart, và update metadata. Sandbox phiên này không có Cargo/network trực tiếp; chưa chạy build/test hoặc screenshot.
- `cargo test` đầy đủ của editor (crate đó link `eframe`). Test trong Dashboard đã chạy được trên sandbox này sau khi bật tạm feature `x11` của `winit` (không commit thay đổi đó).

## Việc kế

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

- 2026-12-03 — Nối UI tải/cập nhật engine Git còn thiếu, worker không khóa UI, kiểm tra checkout, 2 unit test chưa chạy; cập nhật plan/README. Không tag.

- 2026-12-03 — Engine từ git: nút Get engine (git main) clone/pull cc-engine-custom.
- 2026-12-03 — D1.3: test args launch khớp `EditorArgs`, không spawn.
- 2026-12-03 — D0: cài editor từ release, git main, hoặc folder.
- 2026-12-03 — Plan: user chỉ tải Dashboard trước.
- 2026-12-03 — Thêm development plan + handoff.
