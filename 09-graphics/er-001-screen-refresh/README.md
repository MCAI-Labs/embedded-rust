# ER-001 · 智慧屏省下 48 字节，要多写几次？

一帧 64 × 8 的图像总共 512 个像素。假设每次只能写一行中的一段，不能把下一行的像素一起送出去。一批 32 个像素，每行写两次，8 行写 16 次。换成 8 个像素，每行写 8 次，共 64 次。

RGB565 每个像素占 2 字节。因此暂存区从 64 字节降至 16 字节，省了 48 字节。两种方案传输的像素总量相同。

## 运行

在[仓库根目录](../../README.md)执行，首次使用请先按首页说明准备工具链。

```sh
cargo run --locked -p er-001
cargo test --locked --workspace
```

预期输出

```text
32 pixels, 64 bytes, 16 writes
8 pixels, 16 bytes, 64 writes
```

## 对照源码

[主程序](src/main.rs)负责展示数字，[计算库](../../shared/src/lib.rs)用 `width.div_ceil(batch)` 计算每行批次数，再乘行数。批量为零时返回 `None`。

**练习**　把宽度改为 65，每批 32 个像素。得到 24 次还是 17 次？

**答案**　每行的最后 1 个像素也需要一次写入，所以是 3 × 8 = 24 次。17 次是允许跨行合并时的结果。

## 走向真实屏幕

对照 [MoteFrame 的刷新测试](https://github.com/byx-darwin/moteframe/blob/35b8c91660a8775e00839365a049f406f9531667/examples/ui-low-memory/tests/render.rs)，找出它怎样核对像素内容。本课只算次数，无法证明真实帧率、总线时序或功耗。下一步可沿[智慧屏路线](../../projects/smart-display/)记录板上证据。
