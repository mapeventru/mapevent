pub mod generators;
pub mod object_mothers;

use infrastructure::logging::mock_logger::MockLogger;
use sea_orm::sqlx::{postgres::PgPoolOptions, PgPool};
use sea_orm::ConnectOptions;
use std::path::PathBuf;
use std::time::Duration;
use std::{fs, future::Future};
use testcontainers::{
    core::{Mount, WaitFor},
    runners::AsyncRunner,
    ContainerAsync, GenericImage, ImageExt,
};
use uuid::Uuid;

pub fn use_case_mock_setup() -> (Uuid, MockLogger) {
    (Uuid::new_v4(), MockLogger)
}

pub struct TestEnv {
    pub container: ContainerAsync<GenericImage>,
    pub port: u16,
}

pub async fn setup(data_dir: &str) -> anyhow::Result<TestEnv> {
    let wait = WaitFor::message_on_stderr("database system is ready to accept connections");
    let postgis = GenericImage::new("postgis/postgis", "16-3.5-alpine")
        .with_wait_for(wait.clone())
        .with_startup_timeout(Duration::from_secs(240))
        .with_env_var("POSTGRES_USER", "postgres")
        .with_env_var("POSTGRES_PASSWORD", "postgres")
        .with_env_var("POSTGRES_DB", "postgres");

    let host_path = PathBuf::from(data_dir).canonicalize()?;
    let container_request = postgis.with_mount(Mount::bind_mount(
        host_path.to_str().unwrap(),
        "/data".to_string(),
    ));

    let container = container_request.start().await?;
    let port = container.get_host_port_ipv4(5432).await?;

    Ok(TestEnv { container, port })
}

pub async fn create_test_db(env: &TestEnv, db_name: &str) -> anyhow::Result<String> {
    let admin_url = format!(
        "postgres://postgres:postgres@localhost:{}/postgres",
        env.port
    );
    let pool = sea_orm::sqlx::PgPool::connect(&admin_url).await?;

    sea_orm::sqlx::query(&format!("CREATE DATABASE \"{}\"", db_name))
        .execute(&pool)
        .await?;

    Ok(format!(
        "postgres://postgres:postgres@localhost:{}/{}",
        env.port, db_name
    ))
}

pub async fn get_test_db_connection(
) -> impl Future<Output = anyhow::Result<sea_orm::DatabaseConnection>> {
    let env = setup("data").await.unwrap();
    let db_url = create_test_db(&env, "test_remove_event").await.unwrap();
    get_sea_orm_connection(
        db_url,
        vec![
            "create.sql".to_owned(),
            "constraints.sql".to_owned(),
            "insert.sql".to_owned(),
        ],
    )
}

pub async fn get_sea_orm_connection(
    connection_string: String,
    sql_scripts: Vec<String>,
) -> anyhow::Result<sea_orm::DatabaseConnection> {
    let mut opt = ConnectOptions::new("postgres://user:password@host/database");
    opt.max_connections(100);
    let conn = sea_orm::Database::connect(opt)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to connect via SeaORM: {}", e))?;

    let pool = retry_connect(&connection_string).await?;

    for script_path in sql_scripts {
        execute_sql_file(&pool, &script_path).await?;
    }

    Ok(conn)
}

async fn retry_connect(connection_string: &str) -> anyhow::Result<PgPool> {
    let mut attempts = 0;
    loop {
        match PgPoolOptions::new()
            .max_connections(100)
            .connect(connection_string)
            .await
        {
            Ok(pool) => return Ok(pool),
            Err(_e) if attempts < 5 => {
                attempts += 1;
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Err(e) => return Err(e.into()),
        }
    }
}

async fn execute_sql_file(pool: &PgPool, script_path: &str) -> anyhow::Result<()> {
    let sql = fs::read_to_string(script_path)
        .map_err(|e| anyhow::anyhow!("Failed to read SQL script {}: {}", script_path, e))?;

    // split script => separate commands
    let commands = sql.split(';').map(|s| s.trim()).filter(|s| !s.is_empty());

    for command in commands {
        if command.is_empty() {
            continue;
        }

        sea_orm::sqlx::query(command)
            .execute(pool)
            .await
            .map_err(|e| {
                anyhow::anyhow!(
                    "Failed to execute command in {}:\n{}\nError: {}",
                    script_path,
                    command,
                    e
                )
            })?;
    }

    Ok(())
}
