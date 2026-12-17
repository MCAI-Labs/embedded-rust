# 🔌 嵌入式 · 沐宸AI

[沐宸AI 技术网站](https://mcai-labs.github.io/) · [Rust 嵌入式专栏](https://mcai-labs.github.io/embedded-rust/) · [在线阅读 ER-001](https://mcai-labs.github.io/embedded-rust/er-001/)

从认识单片机到做一块智慧屏。手边没有开发板，也可以先在电脑上验证显示算法。涉及烧录的步骤需要核对具体板型。

**第一课 · [ER-001　智慧屏省下 48 字节，要多写几次？](09-graphics/er-001-screen-refresh/)**

用电脑模拟分行刷屏，再对照 MoteFrame 的真实测试。

## 在电脑上运行

安装 Rust 和 Cargo（已用 Rust 1.100.1 验证），在新的工作目录运行。

```sh
git clone https://github.com/MCAI-Labs/embedded-rust.git
cd embedded-rust
cargo run --locked -p er-001
cargo test --locked --workspace
```

默认示例会输出两行结果，分别是 16 次和 64 次写入。这里只模拟调用次数。

## 章节与练习

每章提供一项练习和自查目标，完整教程从 ER-001 开始。

| 章节 | 动手试试 |
| --- | --- |
| [电子基础](./01-electronics/) | 从开发板原理图追踪一颗 LED 的限流电阻和引脚。 |
| [单片机基础](./02-mcu-basics/) | 对照芯片手册区分 Flash、RAM 和外设寄存器。 |
| [工具链与调试](./03-development-setup/) | 记录目标芯片、Rust target、调试器和板卡版本。 |
| [裸机与第一盏灯](./04-bare-metal/) | 画出从复位到第一次 GPIO 写入的调用路径。 |
| [外设](./05-peripherals/) | 画出一次 SPI 屏幕写入中片选和数据线的时序。 |
| [驱动](./06-drivers/) | 设计一个可以注入写入错误的显示接口。 |
| [异步任务](./07-async/) | 给触摸采样和显示刷新画两条任务时间线。 |
| [联网](./08-connectivity/) | 定义设备状态和控制指令的 MQTT 主题。 |
| [图形与刷新](./09-graphics/) | 比较每批 32 像素和 8 像素的写入次数。 |
| [系统能力](./10-system/) | 画出更新、启动检查和回退三个状态。 |
| [验证](./11-testing/) | 给同一个显示需求分别写电脑测试和板上测试。 |

## 配套资料

[智慧屏十阶段路线](projects/smart-display/) · [开发板记录](boards/) · [接线核对表](hardware/) · [公共计算库](shared/)

[学习路线](https://github.com/MCAI-Labs/roadmap/blob/main/learning-paths/embedded-rust.md) · [全部课程](https://github.com/MCAI-Labs/roadmap) · [参与贡献](CONTRIBUTING.md) · [许可](LICENSE) · [MCAI Labs](https://github.com/MCAI-Labs)

---

原创代码采用 MIT，原创教程采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。转载或改编请署名、链接原文与许可，并注明修改。详见 [LICENSE](LICENSE)。
