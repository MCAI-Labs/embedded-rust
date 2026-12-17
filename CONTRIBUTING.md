# 如何参与

欢迎[提交问题](https://github.com/MCAI-Labs/embedded-rust/issues/new)或发起 Pull Request。提问时给出对应章节、复现步骤、期望和实际结果。请先移除密钥、设备标识和私人数据。

## 提交一篇教程

1. 检查现有编号，保留已有文章链接。按[课程模板](https://github.com/MCAI-Labs/roadmap/blob/main/templates/lesson.md)写清目标、步骤、结果与练习。
2. 分开说明电脑模拟、交叉编译和实机结果。板上结论附板型、固件版本和测量方法。
3. 运行 `cargo fmt --all -- --check`、`cargo test --locked --workspace` 和 `cargo clippy --locked --workspace --all-targets -- -D warnings`。
4. 在 PR 中写明验证结果和未覆盖项。新增完整课时后，请同步[教程索引](https://github.com/MCAI-Labs/roadmap/blob/main/articles/index.md)。

原创代码使用 MIT，原创教程使用 CC BY 4.0。贡献前请确认能按[仓库许可](LICENSE)提供内容，并注明第三方材料出处。
