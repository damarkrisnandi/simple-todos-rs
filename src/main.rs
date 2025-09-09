use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: i32,
    title: String,
    completed: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct CreateTodoRequest {
    title: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct UpdateTodoRequest {
    title: Option<String>,
    completed: Option<bool>,
}

struct AppState {
    db_conn: Mutex<Connection>,
}

async fn get_todos(data: web::Data<Arc<AppState>>) -> impl Responder {
    let conn = data.db_conn.lock().unwrap();
    match list_todos(&conn) {
        Ok(todos) => HttpResponse::Ok().json(todos),
        Err(e) => {
            eprintln!("Error getting todos: {}", e);
            HttpResponse::InternalServerError().body("Failed to get todos")
        }
    }
}

async fn create_todo(data: web::Data<Arc<AppState>>, todo: web::Json<CreateTodoRequest>) -> impl Responder {
    let conn = data.db_conn.lock().unwrap();
    match add_todo(&conn, &todo.title) {
        Ok(id) => {
            let new_todo = Todo {
                id,
                title: todo.title.clone(),
                completed: false,
            };
            HttpResponse::Created().json(new_todo)
        },
        Err(e) => {
            eprintln!("Error creating todo: {}", e);
            HttpResponse::InternalServerError().body("Failed to create todo")
        }
    }
}

async fn update_todo(
    data: web::Data<Arc<AppState>>,
    path: web::Path<i32>,
    todo: web::Json<UpdateTodoRequest>
) -> impl Responder {
    let todo_id = path.into_inner();
    let conn = data.db_conn.lock().unwrap();

    match update_todo_db(&conn, todo_id, todo.0) {
        Ok(updated) => {
            if updated {
                HttpResponse::Ok().json(true)
            } else {
                HttpResponse::NotFound().body("Todo not found")
            }
        },
        Err(e) => {
            eprintln!("Error updating todo: {}", e);
            HttpResponse::InternalServerError().body("Failed to update todo")
        }
    }
}

async fn delete_todo(data: web::Data<Arc<AppState>>, path: web::Path<i32>) -> impl Responder {
    let todo_id = path.into_inner();
    let conn = data.db_conn.lock().unwrap();

    match delete_todo_db(&conn, todo_id) {
        Ok(deleted) => {
            if deleted {
                HttpResponse::Ok().json(true)
            } else {
                HttpResponse::NotFound().body("Todo not found")
            }
        },
        Err(e) => {
            eprintln!("Error deleting todo: {}", e);
            HttpResponse::InternalServerError().body("Failed to delete todo")
        }
    }
}

fn add_todo(conn: &Connection, title: &str) -> Result<i32, rusqlite::Error> {
    conn.execute(
        "INSERT INTO todos (title, completed) VALUES (?1, 0)",
        params![title],
    )?;

    Ok(conn.last_insert_rowid() as i32)
}

fn list_todos(conn: &Connection) -> Result<Vec<Todo>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT id, title, completed FROM todos")?;
    let todo_iter = stmt
        .query_map([], |row| {
            Ok(Todo {
                id: row.get(0)?,
                title: row.get(1)?,
                completed: row.get(2)?,
            })
        })?;

    let mut todos = Vec::new();
    for todo in todo_iter {
        todos.push(todo?);
    }

    Ok(todos)
}

fn update_todo_db(conn: &Connection, id: i32, update: UpdateTodoRequest) -> Result<bool, rusqlite::Error> {
    let mut updates = Vec::new();
    let mut params_values: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(title) = update.title {
        updates.push("title = ?");
        params_values.push(Box::new(title));
    }

    if let Some(completed) = update.completed {
        updates.push("completed = ?");
        params_values.push(Box::new(completed));
    }

    if updates.is_empty() {
        return Ok(true); // Nothing to update
    }

    let sql = format!(
        "UPDATE todos SET {} WHERE id = ?",
        updates.join(", ")
    );

    params_values.push(Box::new(id));

    let mut stmt = conn.prepare(&sql)?;
    let params_slice: Vec<&dyn rusqlite::ToSql> = params_values
        .iter()
        .map(|p| p.as_ref())
        .collect();

    let rows = stmt.execute(&params_slice[..])?;
    Ok(rows > 0)
}

fn delete_todo_db(conn: &Connection, id: i32) -> Result<bool, rusqlite::Error> {
    let rows = conn.execute("DELETE FROM todos WHERE id = ?1", params![id])?;
    Ok(rows > 0)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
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

    // Initialize sample data if table is empty
    let count: i32 = conn
        .query_row("SELECT COUNT(*) FROM todos", [], |row| row.get(0))
        .unwrap_or(0);

    if count == 0 {
        add_todo(&conn, "Learn Rust with SQLite").expect("Failed to add sample todo");
        println!("Added sample todo");
    }

    let state = Arc::new(AppState {
        db_conn: Mutex::new(conn),
    });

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
