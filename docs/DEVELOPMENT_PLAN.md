# Development plan — cocos-dashboard-rust

Ngày: 2026-12-03. Context phiên: [HANDOFF.md](HANDOFF.md). Cách ghép ba repo: [REPOS.md](REPOS.md).

## Mục tiêu

Dashboard là launcher, tương đương Unity Hub ở mức dùng được: danh sách project, tạo project từ template, chọn engine cho từng project, mở editor. Không đăng nhập, không cloud.

Editor không quyết định engine. Mọi chọn / thêm / tạo engine nằm ở đây.

## Nguyên tắc (không phá)

- `model.rs` dữ liệu thuần. `service.rs` là use case, chỉ nói chuyện với trait trong `ports.rs`. `infra.rs` implements port. `ui.rs` chỉ vẽ và gọi service.
- Hành vi mới = port mới hoặc method use case mới, không nhét `if` vào UI.
- Use case có test với fake adapter (xem test trong `service.rs`).
- Không depend crate editor. Thứ dùng chung lấy từ `cocos-shared` (`../app/cocos-shared`): engines, engine-features, contract, theme.
- Mở editor chỉ qua `cocos_shared::contract::EditorArgs` (`--project`, `--engine`, `--from-dashboard`).
- Đổi contract: sửa và đẩy repo editor trước, rồi mới sửa Dashboard.
- Template là data: `data/templates.json`, sinh bởi `tools/make-templates.js` từ sample project của editor. Không hard-code cây file trong UI.
- Icon vẽ bằng shape (`cocos_shared::theme`). Không dùng emoji glyph.
- Push `main`. Không tag, không release cho đến khi chủ repo chốt.
- Mỗi lần đẩy code, cập nhật [HANDOFF.md](HANDOFF.md).

## Baseline đã có

- Projects: list, search, tạo từ template, thêm folder có sẵn, engine theo project, mở (nút hoặc double-click), show in folder, xoá khỏi list.
- Engines: nhận diện Cocos Creator đã cài, thêm / tạo custom engine, engine mặc định, đường dẫn editor program.
- Store: `%APPDATA%/cocos-editor-rs/dashboard.json` (máy dev hiện tại là Windows).
- Tìm editor: path gõ trong Engines, hoặc binary cạnh Dashboard, hoặc `../app/target/{release,debug}/`.

## Thứ tự làm

### Phase D1 — Hợp đồng mở project chắc

| # | Việc | Chỗ đụng | Xong khi |
|---|---|---|---|
| D1.1 | Lỗi thiếu editor / thiếu engine hiện rõ | `service.rs`, `ui.rs` | Bấm Open khi chưa có binary hoặc engine folder thì message trong UI, không thoát im. Use case trả lỗi, UI không tự suy path lần hai. |
| D1.2 | Ghi lại editor path đã dùng thành công | `model.rs` `EngineEntry` hoặc settings hiện có, `infra.rs` | Lần sau không phải dò lại nếu user đã chọn. Test fake store. |
| D1.3 | Đối chiếu `EditorArgs` | `infra.rs` chỗ spawn | Args khớp `cocos-shared/src/contract.rs`. Test bắt chuỗi args, không cần spawn process thật. |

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

| # | Việc | Xong khi |
|---|---|---|
| D4.1 | Catalog báo engine hỏng | Folder custom bị xoá: vẫn hiện trong list với trạng thái missing, không crash. |
| D4.2 | Đổi engine của project | Đổi trong list, lưu store, lần Open sau truyền path mới. Không sửa file project nếu editor chưa có field tương ứng; nếu cần ghi `settings/project.json` thì thêm port, không viết file trong UI. |
| D4.3 | Tạo custom engine | Giữ luồng copy từ Creator đã cài + sync `engine-features` qua `cocos-shared`. Không copy `node_modules`. |

### Phase D5 — Chỉ đọc Git (tuỳ chọn, sau D2)

Chỉ khi D1–D3 xong.

- Hiện branch hiện tại của folder project nếu là git repo. Đọc `git rev-parse --abbrev-ref HEAD` qua port. Không commit, không push, không authenticate.
- Fail im thành "không phải git" chứ không chặn Open.

## Ngoài phạm vi

- Đăng nhập, license, cloud project.
- Cài Cocos Creator hộ user.
- Nhúng editor vào process Dashboard.
- Tag release.

## Định nghĩa xong một việc

1. Use case có test fake, `cargo test` pass.
2. UI không chứa rule nghiệp vụ.
3. `docs/HANDOFF.md` cập nhật.
4. Push `main`. Không tag.
