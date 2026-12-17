# embedded-rust 维护约定

使用简体中文，优先给最小可复现的例子。保持章节编号、路径和现有链接稳定。

- 分开说明电脑模拟、交叉编译和实机结果。板上结论附板型、固件版本和测量方法。
- 运行 `cargo fmt --all -- --check`、`cargo test --locked --workspace` 和 `cargo clippy --locked --workspace --all-targets -- -D warnings`。
- 不改动上游项目，不在示例里写真实凭据或个人数据。
- 只把已经存在的教程列为已上线，计划内容明确标注。更新入口时核对 [README](README.md) 与 [贡献指南](CONTRIBUTING.md)。
