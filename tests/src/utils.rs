pub mod generators;
pub mod object_mothers;
pub mod static_table_loader;

use infrastructure::logging::mock_logger::MockLogger;

use lazy_static::lazy_static;
use regex::Regex;
use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection, DbErr, Statement};
use std::{
    fs::{self},
    path::PathBuf,
    str::FromStr,
    time::Duration,
};
use uuid::Uuid;

lazy_static! {
    static ref TABLE_PATTERN: Regex =
        Regex::new(r#"(CREATE TABLE|ALTER TABLE IF EXISTS|REFERENCES)\s+"#).unwrap();
}

pub fn use_case_mock_setup() -> (Uuid, MockLogger) {
    (Uuid::new_v4(), MockLogger)
}

#[derive(Debug)]
pub struct TestContext {
    pub conn: DatabaseConnection,
    schema_name: String,
}

pub async fn get_search_path(db: &DatabaseConnection) -> Result<String, DbErr> {
    let result: Option<String> = db
        .query_one(sea_orm::Statement::from_string(
            db.get_database_backend(),
            "SHOW search_path".to_string(),
        ))
        .await?
        .and_then(|row| row.try_get("", "search_path").ok());

    Ok(result.unwrap_or_else(|| "unknown".to_string()))
}

impl TestContext {
    pub async fn new(migrations_dir_path: &str) -> Self {
        dotenv::dotenv().ok();
        let db_host = std::env::var("DATABASE_HOST").expect("DATABASE_HOST var must be set");
        let test_db_url = format!(
            "postgres://test_user:test_password@{}:5432/test_db",
            db_host
        );
        let schema_name = format!("test_{}", uuid::Uuid::new_v4().to_string().replace("-", ""));
        // println!("schema_name: {}", schema_name);

        let mut opt = ConnectOptions::new(test_db_url);
        opt.max_connections(1);
        opt.acquire_timeout(Duration::from_secs(5));
        let test_db_conn = Database::connect(opt).await.unwrap();

        let set_schema = format!("SET search_path TO {}, public", schema_name);
        let stmt = Statement::from_string(test_db_conn.get_database_backend(), set_schema);
        test_db_conn.execute(stmt).await.unwrap();

        let create_schema = format!("CREATE SCHEMA {};", schema_name);
        let stmt = Statement::from_string(test_db_conn.get_database_backend(), create_schema);
        test_db_conn.execute(stmt).await.unwrap();

        run_migrations(&test_db_conn, &schema_name, migrations_dir_path)
            .await
            .unwrap();
        Self {
            conn: test_db_conn,
            schema_name,
        }
    }
}

impl Drop for TestContext {
    fn drop(&mut self) {
        let schema_name = self.schema_name.clone();
        let conn = self.conn.clone();

        tokio::task::spawn(async move {
            let drop_schema = format!("DROP SCHEMA {} CASCADE;", schema_name);
            println!("drop_schema: {}", drop_schema);
            let stmt = Statement::from_string(conn.get_database_backend(), drop_schema);
            conn.execute(stmt).await.unwrap();
        });
    }
}

pub async fn run_migrations(
    db: &DatabaseConnection,
    schema: &str,
    data_dir_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut path = PathBuf::from_str(data_dir_path).expect("migrations dir correct");
    path.push("migrations");
    if let Ok(entries) = fs::read_dir(path) {
        let mut migration_files: Vec<_> = entries
            .filter_map(Result::ok)
            .filter(|e| {
                e.path()
                    .extension()
                    .map(|ext| ext == "sql")
                    .unwrap_or(false)
            })
            .filter(|e| e.file_name().to_str().unwrap().starts_with('0'))
            .collect();

        migration_files.sort_by_key(|e| e.file_name());

        for entry in migration_files {
            let sql_content = fs::read_to_string(entry.path())?;
            execute_sql_file(db, &sql_content, schema).await.unwrap();
        }
    }

    static_table_loader::load_roles_from_csv(
        db,
        schema,
        format!("{}/data/roles.csv", data_dir_path).as_str(),
    )
    .await
    .unwrap();
    static_table_loader::load_event_statuses_from_csv(
        db,
        schema,
        format!("{}/data/event_statuses.csv", data_dir_path).as_str(),
    )
    .await
    .unwrap();
    static_table_loader::load_categories_from_csv(
        db,
        schema,
        format!("{}/data/categories.csv", data_dir_path).as_str(),
    )
    .await
    .unwrap();

    Ok(())
}

async fn execute_sql_file(
    conn: &DatabaseConnection,
    sql: &str,
    schema: &str,
) -> anyhow::Result<()> {
    // let sql = fs::read_to_string(script_path)
    //     .map_err(|e| anyhow::anyhow!("Failed to read SQL script {}: {}", script_path, e))?;

    // splitting script to separate commands
    let commands = sql.split(';').map(|s| s.trim()).filter(|s| !s.is_empty());

    for command in commands {
        if command.is_empty() {
            continue;
        }

        let command_schemed = TABLE_PATTERN
            .replace_all(command, |caps: &regex::Captures| {
                format!("{} {}.", &caps[1], schema)
            })
            .to_string();

        sea_orm::sqlx::query(&command_schemed)
            .execute(conn.get_postgres_connection_pool())
            .await
            .map_err(|e| {
                anyhow::anyhow!(
                    "Failed to execute command:\n{}\nError: {}",
                    command_schemed,
                    e
                )
            })?;
    }

    Ok(())
}

// pub async fn get_sea_orm_connection(
//     connection_string: String,
//     _sql_scripts: Vec<String>,
// ) -> anyhow::Result<sea_orm::DatabaseConnection> {
//     let conn = retry_connect(&connection_string).await?;
//     // for script_path in sql_scripts {
//     //     execute_sql_file(&conn, &script_path).await?;
//     // }
//     Ok(conn)
// }

// async fn retry_connect(connection_string: &str) -> anyhow::Result<sea_orm::DatabaseConnection> {
//     let mut attempts = 0;
//     loop {
//         let mut opt = ConnectOptions::new(connection_string);
//         opt.max_connections(100);
//         match sea_orm::Database::connect(opt)
//             .await
//             .map_err(|e| anyhow::anyhow!("Failed to connect via SeaORM: {}", e))
//         {
//             Ok(conn) => return Ok(conn),
//             Err(_e) if attempts < 5 => {
//                 attempts += 1;
//                 tokio::time::sleep(Duration::from_secs(1)).await;
//             }
//             Err(e) => return Err(e.into()),
//         }
//     }
// }
