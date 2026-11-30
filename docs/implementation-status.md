# DFM01 基础修复（待编译验收）

本次补齐 config、engine、violation、checks/mod 四个缺失模块，修正 dfm-smt 的 crate 依赖；两份现有 TOML 支持严格解析和有限、正值等约束。它们仍是草案工艺配置，解析成功不代表厂商能力已验证。CLI check/smt/info 暂不调用 todo! 解析/算法：非法输入或配置退出 3，尚未实现退出 4，禁止返回成功或创建/覆盖报告。JSON 序列化显式返回 Result。现有 DFM/SMT 算法仍待实现，直接调用其 scaffold 函数可能 panic，不作为生产 API。报告结构仍是旧草案，不具备完整覆盖证明。

未运行 cargo（本次环境无 Rust 工具链）。新增测试尚待执行：cargo check --workspace、cargo test --workspace。Cargo.lock、许可文件、Rust toolchain/MSRV、依赖版本和许可证仍需验证；暂不盲目改动原几何依赖矩阵。尤其 clipper2-rust 1.3 及 geo feature 需要核实可解析性。后续先完成 Gerber/Excellon 有序极性与几何转换，再开放实际规则和报告。任何尚未实现/无覆盖的检查不得判定可制造。
