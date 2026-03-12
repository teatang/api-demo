# Rust Axum API Demo

基于 Rust Axum 框架的 RESTful API 示例项目。

## 功能特性

- **用户管理**: 用户的增删改查接口
- **部门管理**: 部门的增删改查接口，支持查看部门用户数量
- **数据持久化**: 使用 SQLite 数据库存储
- **日志记录**: API 调用日志按日期保存
- **中文支持**: 完整的简体中文注释

## 技术栈

- Web 框架: [Axum](https://github.com/tokio-rs/axum)
- 数据库: SQLite + [rusqlite](https://github.com/rusqlite/rusqlite)
- 异步运行时: [Tokio](https://github.com/tokio-rs/tokio)
- 日志: [tracing](https://github.com/tokio-rs/tracing)

## 快速开始

### 环境要求

- Rust 1.70+

### 安装依赖

```bash
cargo build
```

### 运行服务

```bash
cargo run
```

服务将在 http://0.0.0.0:8080 启动。

### 运行测试

```bash
cargo test
```

## API 接口

### 健康检查

```bash
GET /health
```

### 部门接口

| 方法   | 路径                    | 描述         |
|--------|-------------------------|--------------|
| GET    | /api/departments        | 获取部门列表 |
| POST   | /api/departments        | 创建部门     |
| GET    | /api/departments/:id   | 获取部门详情 |
| PUT    | /api/departments/:id   | 更新部门     |
| DELETE | /api/departments/:id   | 删除部门     |

### 用户接口

| 方法   | 路径              | 描述       |
|--------|-------------------|------------|
| GET    | /api/users        | 获取用户列表 |
| POST   | /api/users        | 创建用户   |
| GET    | /api/users/:id    | 获取用户详情 |
| PUT    | /api/users/:id    | 更新用户   |
| DELETE | /api/users/:id    | 删除用户   |

## 请求示例

### 创建部门

```bash
curl -X POST http://localhost:8080/api/departments \
  -H "Content-Type: application/json" \
  -d '{"name": "技术部", "description": "技术部门"}'
```

### 创建用户

```bash
curl -X POST http://localhost:8080/api/users \
  -H "Content-Type: application/json" \
  -d '{"name": "张三", "email": "zhangsan@example.com", "department_id": 1}'
```

### 获取用户列表（包含部门名称）

```bash
curl http://localhost:8080/api/users
```

## 项目结构

```
src/
├── main.rs           # 程序入口
├── db/               # 数据库层
│   ├── models.rs    # 数据模型
│   ├── repository.rs # 数据操作
│   └── tests.rs     # 单元测试
├── error.rs         # 错误处理
├── logging.rs       # 日志模块
└── routes/          # API 路由
    ├── department.rs
    └── user.rs
```

## 数据目录

- 数据库文件: `data/api.db`
- API 日志: `data/logs/YYYY-MM-DD.log`

## 开源协议

本项目基于 MIT 协议开源，详见 [LICENSE](LICENSE) 文件。
