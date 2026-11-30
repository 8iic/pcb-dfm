# pcb-dfm

PCB DFM (Design for Manufacturability) / SMT (Surface Mount Technology) 分析引擎，Rust 实现。

对标华秋DFM，基于 Gerber RS-274X + Excellon 钻孔文件，纯几何分析，无需网表。

## 功能目标

- **DFM 分析**：最小线宽、最小间距、铜到板边、孔环、孔间距、开短路检测、阻焊桥、丝印压焊盘、酸角/锐角、孤铜
- **SMT 分析**：锡膏-焊盘匹配、面积比检查、元件聚类识别、方向统一性、钢网桥宽
- **报告输出**：JSON 结构化报告 + SVG 可视化标注

## 技术方案

详见 [docs/technical-spec.md](docs/technical-spec.md)

## 当前实现状态

**尚未完成 DFM/SMT 分析，禁止用于生产放行。** CLI 只验证基本输入和配置，未实现返回非零退出码，不生成检查报告。详见 [实现状态与测试](docs/implementation-status.md)。以下命令是预期接口示例，不代表已可执行完整分析。

## 快速开始（目标接口）

```bash
cargo build --release

# 分析 Gerber 文件目录
pcb-dfm check ./gerber-files/ --rules rules/default.toml

# 仅 SMT 分析
pcb-dfm smt ./gerber-files/

# 输出 SVG 标注
pcb-dfm check ./gerber-files/ --output report.svg
```

## 项目结构

```
pcb-dfm/
├── crates/
│   ├── dfm-gerber/      # Gerber/Excellon 解析 + 多边形化
│   ├── dfm-geometry/    # 几何运算引擎
│   ├── dfm-rules/       # DFM 规则检查引擎
│   ├── dfm-smt/         # SMT 分析
│   └── dfm-report/      # 报告输出
├── src/main.rs          # CLI 入口
└── rules/               # 工艺规则配置
```

## License

MIT OR Apache-2.0

## CAM 诊断 POC

`pcb-dfm probe ./fixtures/minimal-cam` 仅执行受限的上游解析诊断，成功时 analysis_status 仍为 not_run。详见 [CAM probe](docs/cam-probe.md)。尚未编译验收，不能作为制造检查。
