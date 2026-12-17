# ER-001 · 智慧屏省下 48 字节，要多写几次？

皮哥 · 沐宸AI · Rust 嵌入式 / 图形显示

**摘要**　刷新 64 × 8 的 RGB565 区域，每行独立分批。把像素暂存区从 64 字节缩到 16 字节，整帧写入从 16 次增至 64 次。省下 48 字节，代价是多调用 48 次写入接口。

**English summary**　For a 64 × 8 RGB565 region, reducing the scratch buffer from 64 to 16 bytes raises the write count from 16 to 64 when each row is sent separately. MoteFrame’s simulated display checks pixel equality. Hardware timing and power remain unmeasured.

## 01 · 为什么省了内存还要数写入次数？

[RS-001](https://github.com/MCAI-Labs/rust-course/tree/main/01-getting-started/rs-001-hello-display) 算出这帧的像素数据有 1024 字节。假如手头只剩 64 字节暂存空间，可以先生成一小段，写出去，再复用这块空间。

想象你正在评审一个改动。AI 把暂存区缩到原来的四分之一，画面没变。要决定是否合并，你还想知道什么？

先数写入次数。如果每次写之前都要设置显示窗口，小批量的额外开销就值得测。这里约定 **每次最多写一行中的一段，不能跨行**。

## 02 · 先算一行，再算整帧

每行写入次数等于行宽除以每批像素数，遇到余数就再写一次。Rust 用 `width.div_ceil(batch)` 表达向上取整。乘以行数，才是整帧的次数。

| 每批像素 | 暂存区 | 每行写入 | 8 行合计 |
| --- | --- | --- | --- |
| 32 | 32 × 2 = 64 字节 | 64 ÷ 32 = 2 次 | 16 次 |
| 8 | 8 × 2 = 16 字节 | 64 ÷ 8 = 8 次 | 64 次 |

- [演示程序](src/main.rs)固定宽高，只改变每批像素数。
- [分行计算与边界测试](https://github.com/MCAI-Labs/embedded-rust/blob/e1015d03bfb69478f201b8fef6e3602099a2a374/shared/src/lib.rs#L3-L34)先拒绝零批量，再用 `checked_mul` 检查总次数溢出。[当前计算库](../../shared/src/lib.rs)与本课共用。
- [MoteFrame 的渲染测试](https://github.com/byx-darwin/moteframe/blob/35b8c91660a8775e00839365a049f406f9531667/examples/ui-low-memory/tests/render.rs#L98-L140)检查实际数组字节数、像素内容和写入次数。只看次数无法发现一个颜色画错了。

## 03 · 在电脑上做两层验证

准备 Git、Rust 和 Cargo。本次用 macOS、Rust 1.100.1，不需要开发板。首次运行可能下载工具链和依赖。请在没有同名子目录的位置克隆，已有课程仓库可从[根目录](../../README.md)运行最后两行。

**第一层 · 跑本课的次数模型**

```sh
git clone --depth 1 https://github.com/MCAI-Labs/embedded-rust.git
cd embedded-rust
cargo run --locked -p er-001
cargo test --locked --workspace
```

本机输出与上表一致。

```text
32 pixels, 64 bytes, 16 writes
8 pixels, 16 bytes, 64 writes
```

**第二层 · 检查同一幅图是否画对**

另开终端，在一个新目录执行。下列命令只在新克隆中切换版本。两次运行之间只改变 `ui-low-memory` 特性。

```sh
git clone https://github.com/byx-darwin/moteframe.git
cd moteframe
git switch --detach 35b8c91660a8775e00839365a049f406f9531667
cargo test --locked --manifest-path examples/ui-low-memory/Cargo.toml
cargo test --locked --manifest-path examples/ui-low-memory/Cargo.toml --features ui-low-memory
```

在两次输出中分别找 `render.rs` 和 `full_image_uses_actual_selected_array_and_bounded_writes`。测试用 4 个种子生成图案，逐个核对 512 个像素。两种配置各自都要匹配同一份预期图像。

## 04 · 哪些结果可以写进评审意见？

| 条件 | 预期 | 本机观察 |
| --- | --- | --- |
| 64 × 8，每批 32 或 8 | 16 或 64 次 | 两个值与程序输出一致 |
| 65 × 8，每批 32 | 24 次 | `ends_each_row_separately` 通过 |
| 批量为零或次数溢出 | 返回 `None` | `handles_empty_invalid_and_overflow` 通过 |
| MoteFrame 默认配置 | 64 字节，写 16 次，图案正确 | `render.rs` 14 项通过 |
| MoteFrame 低内存配置 | 16 字节，写 64 次，图案正确 | `render.rs` 14 项通过 |

本课 `screen-model` 的 3 项测试全部通过。上游两次测试使用固定提交的独立源码副本。没有交叉编译、烧录或测量真实总线。

**可以写进评审意见**　两种方案都画对了 512 个像素，低内存配置少用 48 字节像素暂存区，多调用 48 次写入接口。实际帧率和功耗待测。

## FAQ · 常见问题

### 写入次数变为四倍，帧率会降到四分之一吗？

无法从次数推算。两种配置传送的像素数据量相同。需要在同一板型、总线频率、画面和驱动配置下测量单帧用时。

### 省下的是整机 RAM 吗？

这里核对的是像素暂存数组。栈、其他缓冲区、驱动和分配器的开销没有计入。

### 为什么批量为零返回 None，宽度为零却返回 Some(0)？

批量为零无法做除法。批量有效时，空区域不需要写入。两个边界在库测试里分别验证。

### 为什么 Cargo 有一段显示 0 tests？

演示程序负责打印结果，测试在 `screen-model` 库中。检查整个工作区输出。上游示例有独立的 Cargo 清单，另看 `render.rs` 的结果。

### 真机每次写入都对应一次总线事务吗？

这里数的是模拟接口调用。驱动可能拆分或合并传输。要确认总线事务数，需要结合驱动记录或逻辑分析仪。

## 练习与参考解法

屏幕宽度加到 65，高度仍是 8，每批最多 32 个像素。你会选 17 次还是 24 次？

<details>
<summary>查看参考解法</summary>

每行拆成 32 + 32 + 1，最后一个像素也要写一次。8 行一共 24 次。把 520 个像素当作连续数据才会得到 17 次。

我在临时副本中改成整帧一次向上取整，再跑工作区测试。`ends_each_row_separately` 失败，实际得到 `Some(17)`，预期为 `Some(24)`。宽度正好能整除时，两种算法会给出相同数字，所以要保留 65 这一例。

</details>

## 下一步

沿[智慧屏路线](../../projects/smart-display/)记录板型、固件版本、屏幕型号和总线参数，再比较同一幅图的单帧耗时。

[Rust 嵌入式](../../README.md) · [学习导航](https://github.com/MCAI-Labs/roadmap) · [通用课程模板](https://github.com/MCAI-Labs/roadmap/blob/main/templates/lesson.md)

沐宸AI · 皮哥及贡献者。原创教程采用 CC BY 4.0，原创代码采用 MIT，第三方源码沿用上游许可。详见[许可说明](../../LICENSE)。
