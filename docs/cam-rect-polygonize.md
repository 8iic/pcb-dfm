# 真实 Gerber 矩形铜曝光转轮廓 POC
复用 lib_gerber_edit 0.7.1 FlatLayer/iter_expanded 有序展开、aperture.shapes 与最终 transform，拒绝负片、issues、非明确铜层扩展名、非Flash、孔洞/多轮廓及非矩形。四角转换 nm 后检查边及点，复用 Clipper 有序极性合成，输出轮廓和两倍面积十进制字符串；非生产报告，analysis_status=not_run。只支持平坦隔离目录内明确铜层（不接受完整CAM包的其他层），不猜测unsupported对象；上游几何及nm舍入仍需完整精度评估。新增 0.6mm²矩形和13mm²暗清暗合成正例、stroke负例。此提交待CI核验。锁文件取自已通过的 CI 46379048009，并仅增本地dfm-gerber->dfm-geometry依赖项，锁定Rust 1.100.1，后续 --locked 检查。完整圆弧、走线、复杂光圈、层跨度、规则和G5仍未实现。

## 实际 CI 验收
2026-11-30，commit 2f2e71948e41ff27f9335b853a4afdf13be90171，https://github.com/8iic/pcb-dfm/actions/runs/46379417332 。固定 Rust 1.100.1，cargo fetch/check/test --locked 通过，累计12项测试通过。新增三个CLI测试验证实际Gerber文件矩形面积和坐标、暗清暗13mm²以及stroke拒绝输出。此验收只覆盖受限合成夹具，不代表生产板兼容或DFM检查通过。
