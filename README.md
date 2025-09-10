# Building a REST API in Rust with Actix-web

This guide walks you through creating a simple RESTful Todo API using Rust and the Actix-web framework. The example is based on a Todo list application that performs CRUD operations on a SQLite database.

## Prerequisites

Before you begin, make sure you have the following installed:

1. **Rust and Cargo** - Install from [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)
2. **Git** (optional) - For version control
3. **A code editor** - VS Code, IntelliJ IDEA with Rust plugin, or any editor of your choice

## Project Structure

A basic Rust web API project structure:

```
simple-todos/
├── Cargo.toml         # Project dependencies and metadata
├── src/
│   └── main.rs        # Application code
└── todos.db           # SQLite database (created when the app runs)
```

## Required Libraries

For our Todo REST API, we'll use the following libraries:

1. **actix-web** - Web framework for Rust
2. **rusqlite** - SQLite database interface
3. **serde** - Serialization/deserialization framework
4. **serde_json** - JSON support for Serde

Here's how they're defined in `Cargo.toml`:

```toml
[dependencies]
rusqlite = { version = "0.30.0", features = ["bundled"] }
serde = { version = "1.0", features = ["derive"] }
actix-web = "4.4.0"
serde_json = "1.0"
```

Note: The `bundled` feature for rusqlite includes SQLite so you don't need to install it separately.

## Step-by-Step Guide to Creating a REST API in Rust

### Step 1: Create a New Rust Project

```bash
cargo new simple-todos
cd simple-todos
```

### Step 2: Set Up Dependencies

Update your `Cargo.toml` file with the required dependencies:

```toml
[package]
name = "simple-todos"
version = "0.1.0"
edition = "2021"

[dependencies]
rusqlite = { version = "0.30.0", features = ["bundled"] }
serde = { version = "1.0", features = ["derive"] }
actix-web = "4.4.0"
serde_json = "1.0"
```

### Step 3: Define Your Data Models

First, define the structures that represent your data:

```rust
// Models for our Todo application
#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: i32,
    title: String,
    completed: bool,
}

// Structure for creating a new todo
#[derive(Debug, Serialize, Deserialize)]
struct CreateTodoRequest {
    title: String,
}

// Structure for updating an existing todo
#[derive(Debug, Serialize, Deserialize)]
struct UpdateTodoRequest {
    title: Option<String>,
    completed: Option<bool>,
}
```

### Step 4: Set Up the Database Connection

Create a state structure to hold the database connection and make it thread-safe:

```rust
struct AppState {
    db_conn: Mutex<Connection>,
}
```

Initialize the database in your main function:

```rust
// Create database connection
let conn = Connection::open("todos.db").expect("failed to open db");

// Create table if it doesn't exist
conn.execute(
    "CREATE TABLE IF NOT EXISTS todos (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        title TEXT NOT NULL,
        completed BOOLEAN NOT NULL
    )",
    [],
).expect("failed to create table");

// Create a shared state with the connection
let state = Arc::new(AppState {
    db_conn: Mutex::new(conn),
});
```

### Step 5: Implement Database Functions

Create functions to interact with the database:

```rust
// Add a new todo
fn add_todo(conn: &Connection, title: &str) -> Result<i32, rusqlite::Error> {
    conn.execute(
        "INSERT INTO todos (title, completed) VALUES (?1, 0)",
        params![title],
    )?;

    Ok(conn.last_insert_rowid() as i32)
}

// List all todos
fn list_todos(conn: &Connection) -> Result<Vec<Todo>, rusqlite::Error> {
    // ... implementation ...
}

// Update a todo
fn update_todo_db(conn: &Connection, id: i32, update: UpdateTodoRequest) -> Result<bool, rusqlite::Error> {
    // ... implementation ...
}

// Delete a todo
fn delete_todo_db(conn: &Connection, id: i32) -> Result<bool, rusqlite::Error> {
    // ... implementation ...
}
```

### Step 6: Create API Endpoint Handlers

Implement async handlers for each API endpoint:

```rust
// GET /todos - Get all todos
async fn get_todos(data: web::Data<Arc<AppState>>) -> impl Responder {
    // ... implementation ...
}

// POST /todos - Create a new todo
async fn create_todo(data: web::Data<Arc<AppState>>, todo: web::Json<CreateTodoRequest>) -> impl Responder {
    // ... implementation ...
}

// PUT /todos/{id} - Update a todo
async fn update_todo(
    data: web::Data<Arc<AppState>>,
    path: web::Path<i32>,
    todo: web::Json<UpdateTodoRequest>
) -> impl Responder {
    // ... implementation ...
}

// DELETE /todos/{id} - Delete a todo
async fn delete_todo(data: web::Data<Arc<AppState>>, path: web::Path<i32>) -> impl Responder {
    // ... implementation ...
}
```

### Step 7: Set Up the HTTP Server

Configure and start the Actix-web server:

```rust
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Database initialization (from step 4)...

    let port = 8082;
    println!("Starting server at http://localhost:{}", port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            .route("/todos", web::get().to(get_todos))
            .route("/todos", web::post().to(create_todo))
            .route("/todos/{id}", web::put().to(update_todo))
            .route("/todos/{id}", web::delete().to(delete_todo))
    })
    .bind(("127.0.0.1", port))?
    .run()
    .await
}
```

### Step 8: Run Your API

Run your application with:

```bash
cargo run
```

Your API should now be available at http://localhost:8082

## API Endpoints

Your REST API now exposes the following endpoints:

| Method | Endpoint      | Description           | Request Body                      | Response                      |
|--------|---------------|-----------------------|-----------------------------------|-------------------------------|
| GET    | /todos        | Get all todos         | None                              | Array of Todo objects         |
| POST   | /todos        | Create a new todo     | `{ "title": "Task name" }`        | The created Todo object       |
| PUT    | /todos/{id}   | Update a todo         | `{ "title": "...", "completed": true }` | Boolean success         |
| DELETE | /todos/{id}   | Delete a todo         | None                              | Boolean success               |

## Understanding the Code

### Shared State

Actix-web uses a shared state pattern to maintain the database connection across multiple requests:

```rust
// Using Arc (Atomic Reference Counting) for thread-safe reference counting
// and Mutex for safe concurrent access to the connection
let state = Arc::new(AppState {
    db_conn: Mutex::new(conn),
});
```

### Error Handling

The API uses Result types and pattern matching to handle potential errors:

```rust
match list_todos(&conn) {
    Ok(todos) => HttpResponse::Ok().json(todos),
    Err(e) => {
        eprintln!("Error getting todos: {}", e);
        HttpResponse::InternalServerError().body("Failed to get todos")
    }
}
```

### Route Parameters

Extracting parameters from routes:

```rust
async fn update_todo(
    data: web::Data<Arc<AppState>>,
    path: web::Path<i32>,  // Extract the ID from the URL path
    todo: web::Json<UpdateTodoRequest>  // Extract the JSON body
) -> impl Responder {
    let todo_id = path.into_inner();
    // ...
}
```

## Next Steps

To enhance your Rust REST API:

1. **Add authentication** - Implement JWT or other auth mechanisms
2. **Add validation** - Validate incoming requests
3. **Improve error handling** - Create custom error types
4. **Add logging** - Implement structured logging
5. **Add tests** - Write unit and integration tests
6. **Add configuration** - Environment-based configuration
7. **Documentation** - Generate API documentation with Swagger/OpenAPI

## Common Issues and Solutions

### CORS Issues

If you need to allow cross-origin requests, add the CORS middleware:

```rust
use actix_cors::Cors;

// In your HttpServer::new closure:
App::new()
    .wrap(Cors::default()
        .allow_any_origin()
        .allow_any_method()
        .allow_any_header())
    // ... rest of your app configuration
```

### Database Connection Pooling

For production use, consider using a connection pool:

```rust
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;

let manager = SqliteConnectionManager::file("todos.db");
let pool = Pool::new(manager).unwrap();
```

### Async Database Operations

SQLite operations are blocking. For a completely non-blocking API, consider using:
- Tokio's blocking task execution
- A different database with async drivers

## Conclusion

You've now created a fully functional REST API in Rust using Actix-web and SQLite! This foundation can be expanded for more complex applications while maintaining Rust's performance and safety guarantees.
