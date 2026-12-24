# rust-potter

用 Rust 重述《哈利·波特》的可执行叙事实验：将重新撰写的白话梗概与强类型剧情状态转移写在同一套 Rust 源码里，覆盖七部 199 章（含尾声）。

仓库**不包含**原书电子全文，不包含原书 EPUB，也不包含导出后的电子书成品；`src/book/` 内为重写的中文梗概与 Rust 剧情事件。

## 声明

- **非官方同人作品，非商业用途，仅供编程与叙事结构学习交流。**
- 原著著作权归 J. K. Rowling 及相应权利人所有。本项目与原作者、出版方无任何关联或授权关系。
- 本仓库内容**未采用 MIT 许可**，作者保留所有权利。

## 构建与测试

使用 Rust 1.85 及以上版本，零第三方依赖，支持完全离线构建：

```sh
cargo test --offline --release
cargo run --offline --release -- verify
```

## 本地导出（自行生成到本地目录）

```sh
mkdir -p dist
cargo run --offline --release --quiet -- code > dist/index.html        # 纯代码与状态展示页
cargo run --offline --release --quiet -- html > dist/reader.html       # 阅读器与试演台
cargo run --offline --release --quiet -- epub > dist/rust-potter.epub  # 本地电子书
```
