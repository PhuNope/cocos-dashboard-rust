# Development plan — cocos-dashboard-rust

Ngày: 2026-12-03. Context phiên: [HANDOFF.md](HANDOFF.md). Cách ghép ba repo khi **build từ source**: [REPOS.md](REPOS.md).

## Mục tiêu

Người dùng chỉ tải Dashboard trước. Dashboard là launcher (mức Unity Hub): cài editor, danh sách project, tạo project từ template, chọn engine, mở editor. Không đăng nhập, không cloud.

Editor không quyết định engine. Mọi chọn / thêm / tạo engine nằm ở đây.

## Cài editor — ba nguồn

Lần đầu chưa có binary, Dashboard hỏi một trong ba cách. Không bắt user clone `app/`, `dashboard/`, `engine/` cạnh nhau. Layout `../app/cocos-shared` chỉ để **biên dịch** Dashboard từ source, không phải cách cài của người dùng.

| Nguồn | Việc Dashboard làm | Không làm |
|---|---|---|
| Phiên bản | Liệt kê GitHub Release `v*` của `PhuNope/cocos-editor-rust`. User chọn một bản. Tải asset đúng OS (`cocos_editor_rs` hoặc `cocos_editor_rs.exe`, tên từ `cocos_shared::contract::exe_name`). Giải vào thư mục quản lý, đặt làm editor đang dùng. | Không tự tạo tag. Danh sách trống cho đến khi chủ repo chốt release. |
| Git mới nhất | `git clone` / `git pull` nhánh `main` của repo editor vào thư mục quản lý. Nếu đã có `target/release/<exe>` thì dùng. Nếu chưa có binary và máy có `cargo`, nút Build chạy `cargo build --release` trong checkout đó. Nút Cập nhật là `git pull --ff-only`. | Không clone engine. Không chạy build im lặng. Không có `cargo` thì báo thiếu toolchain, không giả là đã cài xong. |
| Folder custom | User chỉ một folder. Hợp lệ khi trong đó có đúng tên exe, hoặc `target/release` / `target/debug` như `program_candidates`. Lưu path, không copy. | Không tải, không ghi đè file trong folder đó. |

URL git và repo release nằm trong infra, không phải ô user gõ (tránh clone nhầm remote).

Thư mục bản tải về và checkout git: `config_dir()/editors/` (`cocos_shared::contract::config_dir`, cùng chỗ `dashboard.json`). Folder custom chỉ là con trỏ.

Có thể giữ vài bản. Một bản đang active. Open dùng bản đó. Không còn thì mới `locate_program` (binary cạnh Dashboard hoặc checkout dev).

## Nguyên tắc (không phá)

- `model.rs` dữ liệu thuần. `service.rs` là use case, chỉ nói chuyện với trait trong `ports.rs`. `infra.rs` implements port. `ui.rs` chỉ vẽ và gọi service.
- Hành vi mới = port mới hoặc method use case mới, không nhét `if` vào UI.
- Use case có test với fake adapter (xem test trong `service.rs`). Tải mạng và git dùng fake, không gọi GitHub trong unit test.
- Không depend crate editor. Thứ dùng chung lấy từ `cocos-shared` (`../app/cocos-shared` khi build): engines, engine-features, contract, theme.
- Mở editor chỉ qua `cocos_shared::contract::EditorArgs` (`--project`, `--engine`, `--from-dashboard`).
- Đổi contract: sửa và đẩy repo editor trước, rồi mới sửa Dashboard.
- Template là data: `data/templates.json`, sinh bởi `tools/make-templates.js` từ sample project của editor. Không hard-code cây file trong UI.
- Icon vẽ bằng shape (`cocos_shared::theme`). Không dùng emoji glyph.
- Push `main`. Không tag, không release cho đến khi chủ repo chốt.
- Mỗi lần đẩy code, cập nhật [HANDOFF.md](HANDOFF.md).

## Model dự kiến (D0)

Thêm trong `model.rs`, không để UI giữ rule:

- `EditorOrigin`: `Release`, `Git`, `Folder`.
- `ManagedEditor`: `id`, `origin`, `label`, `path` (path tới file exe), `version`.
- `DashboardState.editors` và `active_editor: Option<String>`.
- Giữ `editor_path` để file `dashboard.json` cũ vẫn đọc được. Bản active mới ưu tiên hơn `editor_path`.

Port mới (tên có thể khớp style `ports.rs` hiện có):

- liệt kê release (tag, tên asset)
- tải một asset vào thư mục đích
- clone hoặc pull một remote cố định
- chạy build trong checkout (chỉ khi use case được gọi)
- kiểm tra folder có đúng exe không

## Baseline đã có

- Projects: list, search, tạo từ template, thêm folder có sẵn, engine theo project, mở (nút hoặc double-click), show in folder, xoá khỏi list.
- Engines: nhận diện Cocos Creator đã cài, thêm / tạo custom engine, engine mặc định, một ô đường dẫn editor program (`editor_path`).
- Store: `dashboard.json` trong `config_dir()`.
- Tìm editor dev: path đã lưu, binary cạnh Dashboard, hoặc `../app/target/{release,debug}/`.

D0 đã có màn chọn nguồn editor và adapter tải release/clone git; chưa nghiệm thu UI thật.

## Thứ tự làm

D0 trước. D1 bám D0, không làm một ô path thứ hai.

### Phase D0 — Chỉ cần Dashboard, rồi lấy editor

Đã code 2026-12-03 (`model.rs`, `ports.rs` `EditorInstaller`, `service.rs`, `infra.rs` `GitHubEditorInstaller`, tab Engines). Chưa chạy curl/git trên UI thật.

| # | Việc | Chỗ đụng | Xong khi |
|---|---|---|---|
| D0.1 | Model + store | `model.rs`, chỗ đọc/ghi `dashboard.json` trong `infra.rs` | JSON cũ chỉ có `editor_path` vẫn mở. Thêm `editors` / `active_editor` không phá field cũ. Test fake store. |
| D0.2 | Ba use case | `ports.rs`, `service.rs` | Chọn release, git latest, folder custom đều trả `ManagedEditor` hoặc lỗi có chữ. UI không tự ghép path. |
| D0.3 | Màn hình | `ui.rs` | Không có editor đang dùng thì thấy ba lựa chọn. Đang có thì hiện tên nguồn + đổi nguồn. Progress và lỗi nằm trên màn này. |
| D0.4 | Open dùng bản active | chỗ spawn trong `infra.rs` | Spawn đúng `path` của bản active, args vẫn là `EditorArgs`. Không spawn khi D0 báo chưa có binary. |

Git: remote cố định `https://github.com/PhuNope/cocos-editor-rust.git`, nhánh `main`. Release: API releases của cùng repo. Asset phải đúng `exe_name(EDITOR_PROGRAM)`.

### Phase D1 — Hợp đồng mở project chắc

| # | Việc | Chỗ đụng | Xong khi |
|---|---|---|---|
| D1.1 | Thiếu editor / thiếu engine | `service.rs`, `ui.rs` | Open khi chưa có editor mở lại D0, không thoát im. Thiếu engine folder thì message, UI không tự suy path lần hai. |
| D1.2 | Nhớ lần chạy được | store | Bản active đã chọn còn sống lần sau. `editor_path` cũ vẫn là fallback. Test fake store. |
| D1.3 | Đối chiếu `EditorArgs` | `infra.rs` chỗ spawn | Args khớp `cocos-shared/src/contract.rs`. Test bắt chuỗi args, không spawn process thật. Đã code 2026-12-03: `editor_launch_args` + `launch_args_match_editor_contract`. |

### Phase D2 — Sắp project (kiểu Hub, bản nhỏ)

| # | Việc | Xong khi |
|---|---|---|
| D2.1 | Tag trên project | Thêm/xoá tag từ menu project. Lưu trong `dashboard.json`. Filter theo một hoặc nhiều tag. Model không biết egui. |
| D2.2 | Sort | Tên, lần mở gần nhất. Lần mở cập nhật khi Open thành công. |
| D2.3 | Cột engine thiếu | Hàng project hiện engine đã chọn và cảnh báo nếu folder không còn. |

Không làm cột Platform build target cho đến khi editor có khái niệm platform ổn.

### Phase D3 — Template

| # | Việc | Xong khi |
|---|---|---|
| D3.1 | Refresh template | Lệnh document lại: `node tools/make-templates.js <editor repo>`. Service chỉ đọc JSON. |
| D3.2 | Chọn template khi New Project | UI liệt kê template từ data (không chỉ 2D Sample). Tên + thư mục đích validate trong service. |
| D3.3 | Scaffold idempotent | Tạo đè folder không rỗng thì từ chối. Test fake filesystem. |

### Phase D4 — Engine health

Engine vẫn là folder (Cocos Creator đã cài hoặc custom). Từ 2026-12-03, tab Engines có thao tác chủ động tải/cập nhật custom engine từ Git, độc lập với D0 (không tự tải khi cài editor).

| # | Việc | Xong khi |
|---|---|---|
| D4.1 | Catalog báo engine hỏng | Folder custom bị xoá: vẫn hiện trong list với trạng thái missing, không crash. |
| D4.2 | Đổi engine của project | Đổi trong list, lưu store, lần Open sau truyền path mới. Không sửa file project nếu editor chưa có field tương ứng; nếu cần ghi `settings/project.json` thì thêm port, không viết file trong UI. |
| D4.3 | Tạo custom engine | Giữ luồng copy từ Creator đã cài + sync `engine-features` qua `cocos-shared`. Không copy `node_modules`. |
| D4.4 | Get/update engine từ Git | Đã thêm UI + worker clone/pull `cc-engine-custom` main, kiểm tra origin/branch, lưu catalog sau thành công, refresh metadata không trùng. 2 unit test chưa chạy; cần nghiệm thu UI. Không tự npm install/build. |

### Phase D5 — Chỉ đọc Git của project (tuỳ chọn, sau D2)

Không nhầm với D0 (git của **editor**).

- Hiện branch hiện tại của folder project nếu là git repo. Đọc `git rev-parse --abbrev-ref HEAD` qua port. Không commit, không push, không authenticate.
- Fail im thành "không phải git" chứ không chặn Open.

### Phase D6 — Dashboard self-update

| # | Việc | Xong khi |
|---|---|---|
| D6.1 | Startup release check + consent | Đã thêm code 2026-12-03: async GitHub latest stable của chính dashboard, so version số với CARGO_PKG_VERSION, bỏ draft/prerelease/invalid tag, popup changelog Update/Later, recheck, offline/404 không chặn. Update mở release chính thức để user tải/thay thủ công; không tự ghi đè. Screenshot skip network. 5 unit tests pass ở G0 (47123389721); UI/network thật chưa nghiệm thu. |
| D6.2 | Automatic verified self-update | Sau khi chủ repo chốt release contract: OS/arch manifest, SHA-256/signature, download staging, helper process chờ Dashboard thoát, atomic replace/backup/rollback, restart + health check; explicit consent, preserve dashboard.json/projects, không tự publish. |

## Ngoài phạm vi

- Đăng nhập, license, cloud project.
- Cài Cocos Creator hộ user.
- Tải hoặc clone `cc-engine-custom` trong D0.
- Nhúng editor vào process Dashboard.
- Dashboard tự tag hoặc tự phát hành editor.
- Bắt user cài Rust mới được dùng folder custom hoặc bản release (Rust chỉ cần cho nhánh git khi chưa có binary).

## Định nghĩa xong một việc

1. Use case có test fake, `cargo test` pass.
2. UI không chứa rule nghiệp vụ.
3. `docs/HANDOFF.md` cập nhật.
4. Push `main`. Không tag.

- G0: Dashboard verification workflow pinned Editor sibling revision and Rust 1.100.1; Windows MSVC and Linux explicit X11 locked tests/debug build. Verify 47123389721 passed Windows/Linux locked tests and debug build; no release. See CI_AND_TOOLCHAIN.md.

- 2026-12-09 — G0/D0 UI smoke: previous Verify 47123389721 passed Windows MSVC and Linux X11 locked tests/debug build (Linux 8 tests, including all 5 D6.1 tests). Add screenshot-only Engines tab selector and skip Editor release listing in screenshot mode (startup Dashboard update already skipped). Linux CI installs Xvfb/xauth/Mesa software driver, runs the actual debug Dashboard twice with isolated APPDATA and 60s timeout, validates nonempty PNG signature and minimum dimensions for Projects and Engines. This is rendering smoke only; no click automation, visual assertions, live Git/network, install or real update acceptance. No local GUI/Cargo execution; new CI pending. Editor 3b2c376 Verify 48277056686 was still in progress at inspection; leave it uninterrupted. No shared pin change, dependency, tag or release.

- 2026-12-09 — G0/D0 X11 runtime dependency: Verify 48277582901 Windows passed; Linux 9 tests and locked build passed but actual render smoke failed in xkbcommon-dl (Library libxkbcommon-x11.so could not be loaded). Install libxkbcommon-x11-dev (runtime and unversioned loader name) and preflight dlopen via Python ctypes before build. Keep both real render probes required. No application/source or lockfile change. New CI pending; no local GUI execution; UI interaction acceptance remains pending. Editor 3b2c376 Verify 48277056686 now passed both Chromium gates. No release/tag.
