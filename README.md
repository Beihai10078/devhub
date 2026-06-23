---
AIGC:
    Label: "1"
    ContentProducer: 001191440300708461136T1XGW3
    ProduceID: c592e66353ca9f5c930cfdc36e341482_33f4ff246ef911f18dd0525400d9a7a1
    ReservedCode1: amFTs5O+0SKgf8W5c441aO59MLZTuqXVuQCO1kxw3Q3A++f7fqMyg1RA8bCrmrp+4Zez6OXm/A7pd2ka45wYaE0F2Tn3ShOnIE4WnkwDPmiLhF7nF5P5WyBUDXRSEcG4GMtmck6qEjl1NSW2KKU7NrLF++ISxgtury/JkI2lgmTeB1LfWD6MiJLl1Gs=
    ContentPropagator: 001191440300708461136T1XGW3
    PropagateID: c592e66353ca9f5c930cfdc36e341482_33f4ff246ef911f18dd0525400d9a7a1
    ReservedCode2: amFTs5O+0SKgf8W5c441aO59MLZTuqXVuQCO1kxw3Q3A++f7fqMyg1RA8bCrmrp+4Zez6OXm/A7pd2ka45wYaE0F2Tn3ShOnIE4WnkwDPmiLhF7nF5P5WyBUDXRSEcG4GMtmck6qEjl1NSW2KKU7NrLF++ISxgtury/JkI2lgmTeB1LfWD6MiJLl1Gs=
---

# DevHub

> 开发者本地工具箱 —— 编码解码、时间戳转换、JSON格式化、端口管理，一个软件全搞定。

## 结构

```
devhub/
├── core/          # 核心引擎 (Rust lib)
├── cli/           # 命令行版 (Rust binary)
└── desktop/       # 桌面版 (Tauri + React)
```

## 功能 (规划)

- [x] Base64 编解码
- [x] 时间戳 ↔ 可读日期
- [ ] JSON/YAML 格式化
- [ ] 正则测试
- [ ] 端口占用查看
- [ ] 色值预览
- [ ] 更多...

## 快速开始

```bash
# 命令行版
cd cli && cargo run

# 桌面版 (需 Node.js)
cd desktop && npm install && npm run tauri dev
```

## 协议

MIT
*（内容由AI生成，仅供参考）*
