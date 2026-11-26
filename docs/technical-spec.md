# PCB DFM/SMT 分析引擎 — 完整技术方案

## 1. 项目背景与目标

### 1.1 对标产品：华秋DFM

华秋DFM 是国内使用最广泛的 PCB 可制造性分析工具，其核心特点：

- **纯 Gerber 输入**：不依赖任何 EDA 源文件（KiCad/AD/EasyEDA），只需标准 Gerber RS-274X + Excellon 钻孔文件
- **无网表分析**：所有电气检查（开短路）通过纯几何推断完成
- **一键式分析**：SMT 分析 + DFM 分析两大模块
- **可视化标注**：在 PCB 设计图上直接标注违规位置

### 1.2 复刻目标

用 Rust 实现等效的分析引擎，要求：

1. 输入兼容：接受标准 Gerber RS-274X + Excellon 文件集
2. 检查覆盖：覆盖华秋DFM 的全部检查项
3. 结果对标：对同一份 Gerber 文件，检查结果与华秋DFM 高度一致
4. 性能优势：利用 Rust 的零成本抽象和并行能力，分析速度不低于华秋DFM
5. 可扩展：规则引擎可配置，支持不同工厂的工艺能力参数

---

## 2. 华秋DFM 技术逆向分析

### 2.1 整体架构推断

基于界面分析和 PCB DFM 领域通用架构，华秋DFM 的处理流水线为：

```
┌─────────────────────────────────────────────────────────────────┐
│                     华秋DFM 架构推断                             │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  输入层          解析层           几何层           分析层         │
│  ───────        ───────         ───────         ───────         │
│  *.gbr ──┐    ┌─ Token ─┐    ┌─ Polygon ─┐   ┌─ Rule ──┐      │
│  *.drl ──┼──▶ │  Parse  │──▶ │  Engine   │──▶│  Engine │──▶ 报告│
│  *.gbr ──┘    └─────────┘    └───────────┘   └─────────┘      │
│  (Outline)        │               │               │             │
│                   ▼               ▼               ▼             │
│              光圈表+指令流    多边形集合+索引    违规列表+坐标     │
│                                                                 │
├─────────────────────────────────────────────────────────────────┤
│  渲染层：2D/3D 可视化 + 违规标注（WebGL/OpenGL）                  │
└─────────────────────────────────────────────────────────────────┘
```

### 2.2 输入文件格式

从华秋DFM 界面图层列表可见，它处理标准的 Gerber 文件集：

| 图层 | 文件格式 | 用途 |
|------|---------|------|
| Top Paste | Gerber RS-274X | 锡膏开窗 → SMT 分析核心输入 |
| Top Silk | Gerber RS-274X | 丝印 → 丝印压焊盘检查 |
| Top Solder | Gerber RS-274X | 阻焊开窗 → 阻焊桥检查 |
| Top Copper | Gerber RS-274X | 铜层 → 线宽/间距/短路检查 |
| Inner2 | Gerber RS-274X | 内层铜 → 内层间距检查 |
| Inner3 | Gerber RS-274X | 内层铜 → 内层间距检查 |
| Bot Copper | Gerber RS-274X | 底层铜 → 同上 |
| Bot Solder | Gerber RS-274X | 底层阻焊 → 同上 |
| Drl | Excellon | 电镀通孔 → 孔环/孔距检查 |
| Npth | Excellon | 非电镀孔 → 结构孔检查 |
| Outline | Gerber RS-274X | 板框 → 铜到板边距离 |

### 2.3 Gerber RS-274X 解析 → 多边形化

Gerber RS-274X 是一组 2D 矢量绘图指令，解析分两步：

**第一步：词法解析**

```
Gerber 文本 → Token 流
  %FSLAX36Y36*%           → 格式声明（前导零省略，绝对坐标，小数6位）
  %MOIN*%                 → 单位（英寸）
  %ADD10R,0.060X0.025*%   → 光圈定义（D10 = 矩形 60×25 mil）
  %ADD11C,0.012*%         → 光圈定义（D11 = 圆形 直径12 mil）
  D10*                    → 选择光圈 D10
  X152400Y304800D03*      → 在 (152.4, 304.8) 闪光（放置焊盘）
  X152400Y304800D01*      → 画线到 (152.4, 304.8)
  X152400Y304800D02*      → 移动到 (不画线)
  G36*...G37*             → 区域填充开始/结束
  %LPD*% / %LPC*%        → 极性：Dark(加铜) / Clear(减铜)
```

**第二步：多边形化**

每种绘图操作转换为闭合多边形的方式不同：

```
闪光 (D03 Flash):
  将光圈形状（圆/矩形/椭圆/自定义宏）
  平移到目标坐标 → 得到一个多边形

画线 (D01 Stroke):
  光圈沿直线路径扫描 → 等效于 Minkowski sum(光圈, 路径线段)
  - 圆形光圈 → 两端半圆的矩形跑道(Stadium)
  - 矩形光圈 → 平行四边形 + 端部矩形

弧线 (G02/G03 Arc):
  将弧线离散化为 N 段折线（N 由弧度和精度决定）
  然后对每段折线做 Stroke 多边形化

区域填充 (G36/G37 Region):
  顶点序列直接闭合为多边形，无需光圈

极性处理 (LPD/LPC):
  LPD (Dark) = 加铜 → 新多边形 union 到当前层
  LPC (Clear) = 减铜 → 新多边形从当前层 difference
  这是实现热焊盘(Thermal Relief)等图案的关键机制

光圈宏 (Aperture Macro):
  基元组合：圆、矩形、环形线、热焊盘、多边形
  每个基元独立多边形化，然后按极性组合
  最终得到一个复合多边形作为光圈形状

步进重复 (SR):
  将当前绘图指令序列在 X/Y 方向重复 N×M 次
  等效于多边形集合的平移复制

光圈块 (AB):
  一组绘图指令定义为可复用的块
  引用时整体平移 → 递归展开
```

**多边形化后的数据结构**：

每一层最终被表示为一个 `MultiPolygon`（多个可能含孔洞的多边形的集合）。
后续所有几何检查都基于这个多边形集合，不再关心原始 Gerber 指令。

### 2.4 Excellon 钻孔文件解析

Excellon 格式比 Gerber 简单得多：

```
工具定义：
  T01C0.300    → T01 号钻头，直径 0.300mm
  T02C0.600    → T02 号钻头，直径 0.600mm

钻孔位置：
  T01          → 选择 T01 钻头
  X15240Y30480 → 在 (15.240, 30.480) 打孔
  X20320Y30480 → 在 (20.320, 30.480) 打孔
```

每个钻孔转化为：`Drill { x, y, diameter, plated }`
PTH（电镀孔）和 NPTH（非电镀孔）通常在不同文件中。

---

## 3. DFM 检查项算法详解

### 3.1 完整检查矩阵

| # | 检查项 | 输入层 | 算法类别 | 实现复杂度 |
|---|--------|--------|---------|-----------|
| 1 | 板子层数 | 所有铜层 | 计数 | ★ |
| 2 | 板子尺寸 | Outline | 板框多边形外接矩形 | ★ |
| 3 | 基础参数 | 全部 | 层叠识别、单位检测 | ★★ |
| 4 | 开短路检测 | 铜层+钻孔 | 连通分量 + 形态学 | ★★★★★ |
| 5 | 电气信号完整性 | 铜层+钻孔 | 跨层连通性追踪 | ★★★★ |
| 6 | 最小线宽 | 铜层 | 距离变换 / 骨架化 | ★★★ |
| 7 | 最小间距 | 铜层 | R-Tree + 多边形距离 | ★★★★ |
| 8 | SMD 面朝向 | 铜+Paste | 焊盘聚类 → 元件识别 | ★★★ |
| 9 | 焊盘大小 | 铜+Paste | 面积/尺寸提取 | ★★ |
| 10 | 孔环大小 | 铜+钻孔 | 焊盘-孔几何差 | ★★★ |
| 11 | 孔到线距离 | 铜+钻孔 | 空间查询+距离 | ★★★ |
| 12 | 铜到板边 | 铜+Outline | 多边形到边框距离 | ★★★ |
| 13 | 孔上焊盘 (Via-in-Pad) | 铜+钻孔+Paste | 点-多边形包含 | ★★ |
| 14 | 阻焊桥宽度 | Solder Mask | 相邻开窗间距 | ★★★ |
| 15 | 丝印压焊盘 | Silk+Copper+Mask | 布尔交集检测 | ★★★ |
| 16 | 锐角/酸角 | 铜层 | 走线角度/几何分析 | ★★ |
| 17 | 孤铜/死铜 | 铜层 | 连通分量标记 | ★★★ |

### 3.2 最小间距检测（Min Clearance）

**这是计算量最大、也是工厂最关心的检查项。**

```
算法：
  输入：同层铜多边形集合 P = {p1, p2, ..., pn}, 阈值 threshold

  1. 对所有多边形建立 R-Tree 空间索引
     每个多边形 pi 的 AABB (axis-aligned bounding box) 作为索引键

  2. 对每个多边形 pi:
     a. 将 pi 的 AABB 四向膨胀 threshold 得到查询窗口 Q
     b. R-Tree 查询：找到 Q 范围内的候选集 C = {pj | AABB(pj) ∩ Q ≠ ∅}
     c. 排除 pi 自身

  3. 对每个候选对 (pi, pj):
     a. 粗筛：AABB_distance(pi, pj) > threshold → 跳过
     b. 精确计算：min_distance(pi, pj)
        - 分解为边-边最短距离
        - 对 pi 的每条边 ei 和 pj 的每条边 ej：
          distance = segment_to_segment_distance(ei, ej)
        - 取所有边对的最小值

  4. 如果 min_distance < threshold:
     记录违规 Violation {
       location: 最近点对的中点坐标,
       actual: min_distance,
       required: threshold,
       objects: (pi_id, pj_id)
     }

  优化策略：
  - 大多边形（铜皮）先做凸分解，每个凸片单独索引
  - Rayon 并行：多个多边形的查询可并行执行
  - 提前剪枝：排除同一连通区域内的相邻边
```

### 3.3 最小线宽检测（Min Trace Width）

```
算法（方案 A — 骨架化法）：
  输入：铜层多边形集合，阈值 min_width

  1. 对每个多边形 p 计算直骨架 (Straight Skeleton)
     骨架 = 多边形内部的中轴线

  2. 在骨架的每个采样点 s:
     local_width = 2 × distance(s, boundary(p))
     即该点到多边形边界的最短距离 × 2 = 局部线宽

  3. 如果 local_width < min_width:
     记录违规

算法（方案 B — 负偏移法，更实用）：
  输入：铜层多边形集合，阈值 min_width

  1. 对多边形做负偏移 (inward offset) 距离 = min_width / 2
     offset_result = clipper2.offset(polygon, -min_width/2)

  2. 如果 offset_result 比原多边形少了某些区域:
     消失的区域 = 原多边形 difference offset_result
     消失区域 = 线宽不足的位置

  3. 如果整个多边形消失 → 整条走线都窄于 min_width

  优势：直接复用 Clipper2 的 offset 能力，实现简单
  劣势：只能报告"是否窄于阈值"，不能报告"实际宽度是多少"
```

### 3.4 铜到板边距离（Copper to Board Edge）

```
算法：
  输入：铜层多边形集合，板框多边形 outline，阈值 edge_clearance

  1. 对 outline 做负偏移 edge_clearance
     safe_zone = clipper2.offset(outline, -edge_clearance)

  2. 对每个铜多边形 p:
     overflow = p.difference(safe_zone)
     如果 overflow 非空 → 该铜皮/走线距板边不足

  或者用距离法：
  1. 对 outline 的每条边 e:
     对铜层多边形建 R-Tree 查询 e 附近 edge_clearance 范围
  2. 计算精确距离
```

### 3.5 孔环检查（Annular Ring）

```
算法：
  输入：钻孔列表 drills，铜层多边形，阈值 min_ring

  1. 对每个钻孔 d = (x, y, diameter):
     a. 在铜层中查找包含点 (x, y) 的多边形 pad
        （用 R-Tree + point-in-polygon 测试）

     b. 如果找到 pad：
        - 简单情况（圆形焊盘）：
          ring = (pad_diameter - drill_diameter) / 2
        - 一般情况（任意形状焊盘）：
          drill_circle = Circle(x, y, diameter/2)
          ring = min_distance(boundary(drill_circle), boundary(pad))
          遍历 drill_circle 边界上 N 个采样点，
          对每个点计算到 pad 边界的距离，取最小值

     c. 如果 ring < min_ring → 违规
     d. 如果没找到 pad → 裸孔，严重违规
```

### 3.6 开短路检测（无网表，纯几何）

**这是华秋DFM 最有技术含量的检查，也是最难复刻的。**

```
短路检测算法：

  1. 同层铜连通分量识别
     a. 对同层所有铜多边形做布尔 Union → 得到合并后的区域集
     b. 每个独立区域 = 一个连通分量 = 一个推断网络

  2. 形态学开运算检测潜在短路
     a. 对每个连通分量 C:
        eroded = clipper2.offset(C, -erosion_radius)   // 腐蚀
        dilated = clipper2.offset(eroded, +erosion_radius) // 膨胀
        // erosion_radius = 工艺最小可靠线宽 / 2

     b. 对比开运算前后：
        如果 dilated 的连通分量数 > C 的连通分量数
        → 原来的 C 中存在"窄桥"连接
        → 窄桥在蚀刻公差下可能导致短路

     c. 窄桥位置 = C.difference(dilated)

  3. 酸角 (Acid Trap) 检测
     两条走线以锐角 (<90°) 相交，锐角内侧蚀刻液难以冲洗
     → 可能残留铜皮导致短路
     a. 检测走线交汇处的角度
     b. 角度 < 阈值 (通常 90°) → 标记为酸角风险

开路检测算法：

  1. 悬空端点检测
     a. 对铜层的所有走线段（Line stroke），提取端点
     b. 端点如果不与任何其他几何对象（焊盘、过孔、走线）相交
        → 标记为悬空端点，疑似开路

  2. 颈部检测
     a. 对每条走线，沿长度方向采样局部宽度
     b. 如果局部宽度显著小于标称宽度 (< 50%)
        → 蚀刻后断裂风险

跨层连通追踪：

  1. 提取所有 PTH (Plated Through Hole) 钻孔
  2. 对每个 PTH 位置 (x, y)：
     在每层铜面查找覆盖该点的铜多边形
     → 该 PTH 连接了哪些层的哪些连通分量

  3. 建立跨层连通图：
     nodes = 各层的连通分量
     edges = PTH 连接
     BFS/DFS → 完整的电气网络

  4. 检查每个网络的完整性：
     - 只有一个焊盘的网络 → 可能是悬空网络
     - 包含多个独立子网的 → 可能是断线
```

### 3.7 阻焊桥宽度（Solder Mask Bridge）

```
算法：
  输入：阻焊层多边形（阻焊开窗），阈值 min_bridge

  阻焊桥 = 两个相邻阻焊开窗之间的阻焊层宽度
  如果太窄，阻焊油墨可能塌陷导致焊盘短路

  1. 对阻焊开窗多边形建 R-Tree
  2. 对每对相邻开窗，计算边缘间距
  3. 间距 < min_bridge → 违规

  等效方法：
  对所有开窗做布尔 union → 膨胀 min_bridge/2 → 检查膨胀后是否合并
  合并了 = 桥宽不足
```

### 3.8 丝印压焊盘（Silk over Pad）

```
算法：
  输入：丝印层多边形，铜焊盘多边形（或阻焊开窗多边形）

  1. 计算丝印与焊盘区域的布尔交集
     overlap = silk.intersection(pad_areas)

  2. 如果 overlap 非空 → 丝印印在了焊盘上
     会影响焊接质量

  注意：通常用阻焊开窗而非铜层作为判断基准
  因为阻焊开窗 = 实际暴露的焊盘区域
```

---

## 4. SMT 分析算法详解

SMT 分析聚焦于贴片工艺相关的检查，主要涉及 Paste 层（锡膏钢网开窗）。

### 4.1 锡膏-焊盘匹配与面积比

```
算法：
  输入：Paste 层开窗多边形，Copper 层焊盘多边形，钻孔列表

  1. 识别 SMD 焊盘（无对应钻孔的铜焊盘）：
     for each copper_pad:
       if not any(drill covers copper_pad center):
         mark as SMD pad

  2. 对每个 Paste 开窗 paste_i:
     a. R-Tree 查询最近的 SMD 焊盘 pad_j
     b. 计算匹配度：
        area_ratio = area(paste_i) / area(pad_j)
        center_offset = distance(centroid(paste_i), centroid(pad_j))
        overflow = paste_i.difference(pad_j)  // 超出焊盘的部分

  3. 检查：
     - area_ratio < 0.5 → 锡量严重不足，虚焊风险
     - area_ratio < 0.7 → 锡量偏少，警告
     - area_ratio > 1.1 → 锡膏溢出，桥接风险
     - center_offset > 阈值 → 钢网对位偏移
     - overflow 面积 > 0 → 锡膏超出焊盘边界

  4. 特殊器件处理：
     BGA：通常需要减锡 (area_ratio ≈ 0.5~0.8)
     QFN 中心热焊盘：通常需要开窗格或减锡
     0201/01005：对偏移量极其敏感
```

### 4.2 钢网桥宽检查

```
算法：
  输入：Paste 层开窗多边形，阈值 min_stencil_bridge (通常 0.1~0.15mm)

  钢网桥 = 两个相邻锡膏开窗之间的钢网薄片
  如果太窄，钢网制作困难且使用中容易变形

  1. 对 Paste 层所有开窗建 R-Tree
  2. 对每对相邻开窗计算边缘间距
  3. 间距 < min_stencil_bridge → 钢网无法正常制作

  这直接影响密间距 IC (QFP, QFN) 的可制造性
```

### 4.3 元件聚类与识别

```
算法：
  输入：Paste 层开窗多边形集合

  1. 提取每个开窗的质心坐标
  2. DBSCAN 聚类：
     - eps = 元件内焊盘最大间距阈值 (如 5mm)
     - min_points = 2
     每个聚类 = 一个推断元件

  3. 元件类型识别：
     a. 聚类内焊盘数 = 2 且对称排列
        → 两端器件 (电阻/电容/电感)
        → 根据焊盘尺寸推断封装: 0402/0603/0805/1206

     b. 聚类内焊盘 = 3, L形排列
        → SOT-23 或三端器件

     c. 聚类内焊盘成线性排列（单侧或双侧）
        → SOP/SSOP/TSSOP/QFP

     d. 聚类内焊盘成矩阵排列
        → BGA
        → 根据球间距推断 ball pitch

     e. 中心有大焊盘 + 四周小焊盘
        → QFN/DFN

  4. 元件方向检测：
     对每个两端器件，计算长轴方向（0° 或 90°）
     统计方向分布，不统一 → 影响贴片效率的警告
```

### 4.4 波峰焊/回流焊兼容性

```
算法：
  输入：元件列表（含面和类型），板子信息

  对于混装板（Top SMD + Bottom THT）：
  1. 识别底面 SMD 元件
  2. 分析 SMD 焊盘长轴方向与板子长边方向的关系
  3. 长轴垂直于波峰焊行进方向 → 桥接风险高

  对于全贴片板（双面回流焊）：
  1. 底面重型元件检查（面积/质量推断）
  2. 第二次回流时是否有掉件风险
```

---

## 5. 核心几何运算需求

### 5.1 运算清单

| 运算 | 用途 | 调用频率 | 性能敏感 |
|------|------|---------|---------|
| Boolean Union | 铜层合并、连通分量 | 极高 | ★★★★★ |
| Boolean Intersection | 丝印压焊盘、锡膏溢出检测 | 高 | ★★★ |
| Boolean Difference | LPC 极性处理、开运算 | 高 | ★★★★ |
| Polygon Offset (+/-) | 形态学开运算、间距膨胀检测、线宽检测 | 高 | ★★★★ |
| Min Distance (poly-poly) | 间距检查、铜到板边 | 极高 | ★★★★★ |
| Point-in-Polygon | 钻孔定位、焊盘归属 | 高 | ★★★ |
| R-Tree Query | 所有近邻查询的加速 | 核心基础 | ★★★★★ |
| Polygon Area | 锡膏面积比 | 中 | ★ |
| Centroid | 元件聚类、匹配 | 中 | ★ |
| Convex Decomposition | 大铜皮加速 | 低 | ★★ |
| Straight Skeleton | 线宽检测（可选） | 低 | ★★ |
| Connected Components | 开短路、孤铜 | 中 | ★★★ |

### 5.2 性能瓶颈分析

最耗时的操作排序：
1. **最小间距检查** — O(n²) 最坏情况，需 R-Tree 剪枝降到 O(n·log(n))
2. **铜层布尔 Union** — 大铜皮的布尔运算，多边形顶点数可达数万
3. **开短路检测** — 需要先做 Union，再做形态学运算
4. **线宽检测** — 骨架化在复杂多边形上可能较慢

并行化策略：
- 各层的检查可完全并行（Rayon 线程池）
- 同层的多边形对距离计算可并行
- 布尔运算本身较难并行，但可对独立区域分别处理

---

## 6. Rust 技术选型

### 6.1 依赖库评估

| 层 | 库 | 版本 | 能力 | 评估 |
|----|-----|------|------|------|
| **Gerber 解析** | `lib_gerber_edit` | 0.7.2 | RS-274X + Excellon 解析，**含 flatten（多边形化）** | ✅ 首选 |
| | `gerber_parser` + `gerber-types` | 0.5.0 / 0.7.0 | 解析为 AST，不含多边形化 | 备选底层 |
| | `gerberx2` | 0.1.2 | Gerber X2 属性扩展解析 | 补充 |
| **布尔运算** | `i_overlay` | 9.2.0 | Union/Intersection/Difference/XOR，纯 Rust，v9 成熟 | ✅ 首选 |
| **多边形偏移** | `clipper2-rust` | 1.3.0 | Clipper2 纯 Rust 移植，含 InflatePaths | ✅ Offset 首选 |
| **空间索引** | `rstar` | 0.14.0 | R*-Tree，georust 生态核心 | ✅ 唯一选择 |
| **几何类型+算法** | `geo` | 0.33.1 | 距离、面积、包含、简化、凸包等 | ✅ 基础类型 |
| **骨架化** | `geo-straight-skeleton` | 0.1.1 | f64 直骨架，MIT 许可 | ✅ 线宽方案 A |
| **参考实现** | `boardc` | 0.1.0 | 完整 DRC 引擎（Rust），用 clipper2-rust | 📖 重要参考 |

### 6.2 类型互操作

关键问题：三个几何库 (`geo`, `i_overlay`, `clipper2-rust`) 使用不同的多边形表示。
需要统一的转换层：

```rust
// dfm-geometry/src/convert.rs

/// geo::MultiPolygon ↔ i_overlay 多边形格式
/// geo::MultiPolygon ↔ clipper2-rust Paths64 格式
/// lib_gerber_edit flatten 结果 → geo::MultiPolygon

// i_overlay 使用 i_float 的整数坐标（性能更好）
// clipper2-rust 使用 i64 整数坐标
// geo 使用 f64 浮点坐标

// 策略：内部统一用 i64 整数坐标（纳米精度），
// 仅在输入输出边界做 f64 转换
const SCALE: f64 = 1_000_000.0;  // 1mm = 1,000,000 纳米
```

### 6.3 Cargo 工作区依赖

```toml
[workspace]
members = ["crates/*"]
resolver = "2"

[workspace.dependencies]
# -- Gerber 解析 --
lib_gerber_edit = { version = "0.7", features = ["parallel"] }
gerber-types = "0.7"

# -- 几何引擎 --
i_overlay = { version = "9", features = ["allow_multithreading"] }
clipper2-rust = { version = "1.3", features = ["geo"] }
geo = "0.33"
geo-types = "0.7"
rstar = "0.14"
geo-straight-skeleton = "0.1"

# -- 通用 --
rayon = "1"
serde = { version = "1", features = ["derive"] }
toml = "0.8"
clap = { version = "4", features = ["derive"] }
thiserror = "2"
tracing = "0.1"
tracing-subscriber = "0.3"
```

---

## 7. 项目结构

```
pcb-dfm/
├── Cargo.toml                    # workspace 根
├── README.md
├── docs/
│   └── technical-spec.md         # 本文档
│
├── crates/
│   ├── dfm-gerber/               # Gerber/Excellon 解析 + 多边形化
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── parser.rs         # 包装 lib_gerber_edit
│   │       ├── flatten.rs        # Gerber → 多边形集合
│   │       ├── drill.rs          # Excellon 解析
│   │       ├── stackup.rs        # 层叠自动识别
│   │       └── types.rs          # PcbData 核心数据结构
│   │
│   ├── dfm-geometry/             # 几何运算引擎
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── boolean.rs        # 布尔运算 (i_overlay 封装)
│   │       ├── offset.rs         # 膨胀/收缩 (clipper2-rust 封装)
│   │       ├── distance.rs       # 多边形距离 (geo 封装)
│   │       ├── spatial.rs        # R-Tree 空间索引 (rstar 封装)
│   │       ├── skeleton.rs       # 骨架化
│   │       ├── connected.rs      # 连通分量分析
│   │       └── convert.rs        # geo ↔ i_overlay ↔ clipper2 类型转换
│   │
│   ├── dfm-rules/                # DFM 规则检查引擎
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── config.rs         # 工艺规则配置 (TOML 反序列化)
│   │       ├── engine.rs         # 规则执行引擎 (并行调度)
│   │       ├── violation.rs      # 违规报告结构
│   │       └── checks/
│   │           ├── mod.rs
│   │           ├── min_trace.rs      # 最小线宽
│   │           ├── min_space.rs      # 最小间距
│   │           ├── annular_ring.rs   # 孔环
│   │           ├── copper_edge.rs    # 铜到板边
│   │           ├── hole_spacing.rs   # 孔到线/孔到孔
│   │           ├── open_short.rs     # 开短路
│   │           ├── solder_bridge.rs  # 阻焊桥
│   │           ├── silk_pad.rs       # 丝印压焊盘
│   │           ├── acid_trap.rs      # 酸角/锐角
│   │           └── orphan_copper.rs  # 孤铜
│   │
│   ├── dfm-smt/                  # SMT 分析
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── paste_match.rs    # 锡膏-焊盘匹配
│   │       ├── area_ratio.rs     # 面积比检查
│   │       ├── component.rs      # 元件聚类识别 (DBSCAN)
│   │       ├── orientation.rs    # 元件方向统一性
│   │       └── stencil.rs        # 钢网桥宽检查
│   │
│   └── dfm-report/               # 报告输出
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── json.rs           # JSON 结构化报告
│           ├── svg.rs            # SVG 标注可视化
│           └── html.rs           # HTML 报告
│
├── src/
│   └── main.rs                   # CLI 入口 (clap)
│
└── rules/
    ├── default.toml              # 默认工艺规则
    ├── jlcpcb.toml               # 嘉立创工艺规则
    └── pcbway.toml               # PCBWay 工艺规则
```

---

## 8. 工艺规则配置格式

```toml
# rules/default.toml
# 默认工艺规则 — 对标常规 PCB 厂能力

[info]
name = "默认工艺规则"
description = "适用于大多数 PCB 工厂的通用规则"

[board]
min_layers = 1
max_layers = 32

[trace]
min_width_mm = 0.1          # 最小线宽 (mm)
min_width_inner_mm = 0.1    # 内层最小线宽

[clearance]
min_copper_mm = 0.1         # 铜-铜最小间距
min_copper_edge_mm = 0.2    # 铜到板边最小间距
min_silk_pad_mm = 0.05      # 丝印到焊盘最小间距

[drill]
min_hole_mm = 0.2           # 最小钻孔直径
min_annular_ring_mm = 0.15  # 最小孔环宽度
min_hole_to_hole_mm = 0.25  # 孔到孔最小间距
min_hole_to_trace_mm = 0.2  # 孔到线最小间距

[solder_mask]
min_bridge_mm = 0.1         # 最小阻焊桥宽度
min_opening_mm = 0.05       # 最小阻焊开窗

[paste]
min_stencil_bridge_mm = 0.1 # 最小钢网桥宽
area_ratio_min = 0.5        # 锡膏/焊盘面积比下限
area_ratio_max = 1.1        # 锡膏/焊盘面积比上限
max_offset_mm = 0.05        # 锡膏偏移容限

[open_short]
erosion_radius_mm = 0.05    # 开运算腐蚀半径（短路检测灵敏度）
min_neck_ratio = 0.5        # 颈部宽度比（开路检测灵敏度）
```

---

## 9. 分阶段实施计划

### Phase 1 — Gerber 解析与多边形化（2~3 周）

**目标**：能读取标准 Gerber + Excellon 文件集，输出每层的 `MultiPolygon`

**任务**：
1. 用 `lib_gerber_edit` 加载 Gerber 文件目录 → Board 对象
2. 调用 flatten 获取每层的纯几何对象
3. 将 flatten 结果转换为 `geo::MultiPolygon`
4. 解析 Excellon 钻孔文件
5. 自动识别层叠结构（哪个文件对应哪一层）
6. 建立每层的 R-Tree 空间索引

**验证**：用 io板设计导出的 Gerber 文件测试，SVG 渲染每层多边形确认解析正确

**风险与对策**：
- `lib_gerber_edit` flatten 精度不足 → 自建基于 `gerber_parser` + `clipper2-rust` 的多边形化
- 弧线离散精度 → 参数化弦误差阈值

### Phase 2 — 基础 DFM 检查（3~4 周）

**按优先级实现**（工厂最关心的排前面）：

1. **最小间距** — R-Tree + `geo::EuclideanDistance`
2. **最小线宽** — `clipper2-rust` 负偏移法
3. **铜到板边** — outline 距离检查
4. **孔环检查** — drill vs copper pad 几何差
5. **孔到线距离** — drill circle 对 copper trace 距离
6. **阻焊桥宽度** — solder mask 相邻开窗间距
7. **丝印压焊盘** — `i_overlay` 交集检测

**验证**：与华秋DFM 对同一份 Gerber 的检查结果做对比，逐项校准阈值

### Phase 3 — 开短路检测（3~4 周，最难）

1. 同层连通分量 → `i_overlay` union + 连通标记
2. 跨层连通 → PTH 钻孔作为层间桥梁
3. 短路检测 → `clipper2-rust` morphological opening
4. 开路检测 → 悬空端点识别 + 颈部宽度检测

**验证**：制作已知有短路/开路的测试 Gerber 文件，确认检出率

### Phase 4 — SMT 分析（2~3 周）

1. Paste-Pad 匹配 → R-Tree 最近邻
2. 面积比检查
3. 钢网桥宽 → Paste 层相邻开窗间距
4. 元件聚类 (DBSCAN on pad centroids)
5. 元件方向统一性检查

### Phase 5 — 报告与 CLI（1~2 周）

1. JSON 结构化报告
2. SVG 可视化标注（违规位置红框 + 距离标注）
3. HTML 报告（嵌入 SVG）
4. CLI 入口 (`clap`)
5. 多规则配置支持

---

## 10. 技术风险与对策

| 风险 | 影响 | 概率 | 对策 |
|------|------|------|------|
| `lib_gerber_edit` flatten 输出不够精确或不完整 | Phase 1 阻塞 | 中 | 备选：自建基于 `gerber_parser` 的多边形化引擎 |
| `geo-straight-skeleton` 对复杂多边形崩溃 | 线宽方案 A 不可用 | 中 | 改用 clipper2 负偏移法（方案 B） |
| 大铜皮的间距检查性能差 | 秒级 → 分钟级 | 高 | 凸分解 + R-Tree 分片 + rayon 并行 |
| 开短路误报率高 | 实用性差 | 高 | 参考 boardc 的 DRC 实现，调优阈值 |
| `i_overlay` 和 `clipper2-rust` 结果不一致 | 交叉调用时几何不匹配 | 低 | 统一用整数坐标，严格转换层 |
| 元件聚类效果差（密集板） | SMT 分析失准 | 中 | 结合 Paste + Copper 双层信息辅助聚类 |

---

## 11. 参考资源

### 开源实现
- **boardc** (Rust) — DRC 引擎参考：https://github.com/owahltinez/boardc
- **KiCad DRC** (C++) — 最成熟的开源 DRC：https://gitlab.com/kicad/code/kicad
- **gerbonara** (Python) — Gerber 解析参考：https://github.com/jaseg/gerbonara

### 算法参考
- Clipper2 文档：https://angusj.com/clipper2/
- R-Tree 论文：Guttman, "R-Trees: A Dynamic Index Structure for Spatial Searching", 1984
- DBSCAN 聚类：Ester et al., "A Density-Based Algorithm for Discovering Clusters", 1996
- Straight Skeleton：Aichholzer et al., "A Novel Type of Skeleton for Polygons", 1995

### 标准规范
- Gerber RS-274X 格式规范：https://www.ucamco.com/en/gerber
- Excellon 格式规范
- IPC-2221 (PCB 设计通用标准)
- IPC-7351 (SMD 焊盘设计标准)
