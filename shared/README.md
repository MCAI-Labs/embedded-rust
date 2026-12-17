# 屏幕计算库

[源码与测试](src/lib.rs)只依赖 core。输入依次为行宽、行数和批量上限，单位均按像素或行计。直接运行 `cargo test -p screen-model`。本模型假定每次写入不能跨行。
