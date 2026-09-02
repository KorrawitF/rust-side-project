# Experimental - User Management API

A high-performance REST API built with Rust for user management and authentication. This project demonstrates modern Rust web development practices using async/await, type safety, and scalable architecture patterns.

## 🚀 Features

- **User Management**: Create and manage user accounts
- **Authentication**: Built-in authentication middleware
- **Password Security**: Secure password hashing using SHA-2
- **Database Migrations**: Automated database schema management
- **Async Runtime**: High-performance async server using Tokio
- **Type-Safe ORM**: SeaORM for database operations
- **RESTful API**: Clean and intuitive API design

## 🛠️ Tech Stack

- **Language**: Rust (Edition 2024)
- **Web Framework**: [Axum](https://github.com/tokio-rs/axum) - Fast and ergonomic web framework
- **Async Runtime**: [Tokio](https://tokio.rs/) - Asynchronous runtime
- **Database ORM**: [SeaORM](https://www.sea-ql.org/SeaORM/) - Async ORM for Rust
- **Database**: MySQL
- **Password Hashing**: SHA-2
- **Serialization**: Serde

## 📋 Project Structure

```
.
├── Cargo.toml                 # Workspace configuration
├── src/
│   ├── main.rs               # Application entry point
│   ├── lib.rs                # Library exports
│   ├── config.rs             # Configuration management
│   ├── controller/           # HTTP request handlers
│   │   ├── mod.rs
│   │   └── user.rs           # User-related endpoints
│   ├── model/                # Data models
│   │   ├── mod.rs
│   │   └── user.rs           # User entity model
│   ├── repository/           # Data access layer
│   │   ├── mod.rs
│   │   ├── repo_trait.rs     # Repository trait definitions
│   │   └── user.rs           # User repository implementation
│   ├── service/              # Business logic layer
│   │   ├── mod.rs
│   │   └── create_user.rs    # User creation service
│   ├── middlewares/          # HTTP middlewares
│   │   ├── mod.rs
│   │   └── authentication.rs # Authentication middleware
│   ├── setup/                # Application setup
│   │   ├── mod.rs
│   │   └── database.rs       # Database connection setup
│   └── utils/                # Utility functions
│       ├── mod.rs
│       └── hashing.rs        # Password hashing utilities
└── migration/                # Database migrations
    ├── Cargo.toml
    └── src/
        ├── main.rs
        └── m20251113_063559_user_table.rs
```

## ⚙️ Prerequisites

- Rust 1.70+ (with Cargo)
- MySQL 5.7+
- Tokio runtime

## 🚦 Getting Started

### 1. Clone the Repository

```bash
git clone <repository-url>
cd rust-side-project
```

### 2. Setup Environment Variables

Create a `.env` file in the project root:

```env
SERVER_HOST=0.0.0.0
SERVER_PORT=8000

DATABASE_HOST=localhost
DATABASE_PORT=3306
DATABASE_USERNAME=root
DATABASE_PASSWORD=your_password
DATABASE_DB=experimental
```

### 3. Create Database

```bash
mysql -u root -p
CREATE DATABASE experimental;
EXIT;
```

### 4. Run Migrations

```bash
cargo run -p migration
```

### 5. Build and Run

```bash
cargo build --release
cargo run
```

The API server will start on `http://0.0.0.0:8000`

## 📚 API Endpoints

### Create User

**POST** `/users`

Request body:
```json
{
  "name": "John Doe",
  "email": "john@example.com",
  "password": "secure_password"
}
```

Response (201 Created):
```json
{
  "id": 1,
  "name": "John Doe",
  "email": "john@example.com",
  "password": "hashed_password",
  "created_at": "2025-01-01T12:00:00Z"
}
```

## 🏗️ Architecture

This project follows a **layered architecture** pattern:

- **Controller Layer**: Handles HTTP requests and responses
- **Service Layer**: Contains business logic and validation
- **Repository Layer**: Data access and database operations
- **Model Layer**: Data structures and entities
- **Middleware Layer**: Cross-cutting concerns (authentication, logging)
- **Utils Layer**: Reusable utility functions

## 🔒 Security

- Passwords are hashed using SHA-2 algorithm
- Authentication middleware for route protection
- Type-safe database queries with SeaORM
- Environment variable-based configuration

## 🧪 Testing

```bash
# Run tests
cargo test

# Run with verbose output
cargo test -- --nocapture
```

## 📦 Dependencies

- `axum`: Web framework
- `tokio`: Async runtime
- `sea-orm`: Database ORM
- `serde`: Serialization/deserialization
- `sha2`: Password hashing
- `dotenv`: Environment configuration

## 🔧 Development

### Format Code

```bash
cargo fmt
```

### Lint Code

```bash
cargo clippy
```

### Build Documentation

```bash
cargo doc --open
```

## 📝 License

This project is open source and available under the [MIT License](LICENSE).

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📧 Contact

For questions or suggestions, please open an issue on GitHub.

---

**Note**: This is an experimental side project for learning and demonstrating Rust web development best practices.
