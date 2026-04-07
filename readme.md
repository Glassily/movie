(The file `d:\vs\rust\learn\movie\readme.md` exists, but is empty)
# Movie — 电影管理工具

一个用 Rust 编写的简单命令行应用，用于管理电影/光盘信息（导入、列出、添加、删除、修改、登录等）。项目演示了使用 `clap` 构建子命令的方式，并将数据保存为本地文件（如 `movies.json` / `DVDs.txt`）。

**主要功能**
- 用户登录 / 注销 (`login`, `logout`)
- 列出所有电影 (`list`)
- 添加电影条目 (`add`)
- 删除电影条目 (`delete`)
- 编辑电影条目 (`edit`)
- 从文件导入电影数据 (`import`)

**文件**
- `DVDs.txt`：示例的导入文件（行式/自定义格式，视实现而定）。
- `movies.json`：程序可选的本地数据文件（如果实现了 JSON 存储）。

## 构建与运行

确保已安装 Rust 工具链（rustc / cargo）。在项目根目录运行：

```
cargo build --release
```

开发模式下直接运行（会编译并执行）：

```
cargo run -- <command> [options]
```

示例（在项目根目录）：

- 登录：

```
cargo run -- login --username dave
```

- 注销：

```
cargo run -- logout
```

- 列表（列出所有电影）：

```
cargo run -- list
```

- 添加（示例）：

```
cargo run -- add --disc 1 --year 1999 --title "The Movie" --remark "收藏"
```

- 删除（示例）：

```
cargo run -- delete --disc 1 --index 2
```

- 编辑（示例）：

```
cargo run -- edit --disc 1 --index 2
```

- 从文件导入（示例）：

```
cargo run -- import --path DVDs.txt --append true
```

注意：命令行选项由 `clap` 定义，具体参数和用途请参见 `src/main.rs`。

## 开发者说明
- 代码位于 `src/`：主要模块包括 `main.rs`（CLI）、`handler.rs`（各子命令处理）、`models.rs`、`services.rs` 等。
- 若要修改或扩展命令，请编辑 `src/main.rs` 中的 `Commands` 枚举并相应实现处理逻辑。

## 贡献与许可
欢迎提出 issue 或 PR。此项目遵循 MIT/类似开源协议（如需声明，请在此处写上具体许可）。

---
自动生成的 README，仅作说明；若需更详细的用法或示例（或中文/英文版切换），告诉我即可更新。
