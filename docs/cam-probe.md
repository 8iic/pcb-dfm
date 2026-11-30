# CAM 解析诊断 POC（DFM02 起步）
使用 lib_gerber_edit 0.7.1 的 Board::from_folder / LoadResult / Board::diagnostics；参考 https://docs.rs/lib_gerber_edit/0.7.1/lib_gerber_edit/board/struct.Board.html 。probe 命令仅针对已隔离的平坦暂存目录，检查普通文件、数量/大小、扩展名、上游加载结果、层数及解释诊断；返回解析诊断 JSON，analysis_status 永远 not_run，不是DFM检查或生产报告。严格扩展名范围是POC限制，不能直接处理含README/BOM/嵌套目录的生产包；暂不支持所有制造格式。上游解析成功不代表CAM完整或几何正确。check/smt/info 仍未实现且非零退出。新增自有合成矩形flash夹具和正负例测试。
clipper2-rust 调整到公开文档可查的1.2.0并移除未声明的geo feature，见 https://docs.rs/crate/clipper2-rust/1.2.0 。并非已完成依赖解析。未生成 Cargo.lock；未本地编译（当前环境无Rust且网络受限）。下一步验证编译、上游flatten、LPD/LPC有序合成、孔/层跨度和整数坐标，再开放真正的检查规则。不可用于G5。目录安全前提是Worker控制的只读快照；本函数不能替代进程隔离、压缩包安全解析、TOCTOU防护、资源限额和权限验证。

## 矩形极性合成 POC
新增 dfm_geometry::cam_rect，使用纳米整数与 Clipper64 显式执行状态处理有序 Dark/Clear/恢复岛，保留孔洞绕向。仅接受受限轴对齐矩形曝光序列，尚未接入 lib_gerber_edit FlatLayer、圆弧/光圈宏/负片/钻孔，也不执行 DFM。三组面积、顺序及非法输入测试新增，待对应 CI 运行确认。
