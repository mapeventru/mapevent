use sea_orm::ConnectOptions;
use std::time::Duration;
use tokio::time::sleep;

pub async fn get_sea_orm_connection(
    connection_string: &str,
) -> anyhow::Result<sea_orm::DatabaseConnection> {
    let mut retries = 5;
    while retries > 0 {
        let mut opt = ConnectOptions::new(connection_string.to_owned());
        opt.max_connections(100)
            .min_connections(10)
            .connect_timeout(Duration::from_secs(5))
            .acquire_timeout(std::time::Duration::from_secs(10))
            .sqlx_logging(false);

        match sea_orm::Database::connect(opt).await {
            Ok(db) => return Ok(db),
            Err(e) => {
                log::warn!("Failed to connect to DB (retries left: {}): {}", retries, e);
                retries -= 1;
                sleep(Duration::from_secs(2)).await;
            }
        }
    }
    Err(anyhow::anyhow!("Exhausted retries for DB connection"))
}
