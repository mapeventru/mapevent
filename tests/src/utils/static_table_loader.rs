use csv::ReaderBuilder;
use infrastructure::repositories::seaorm::entity::{categories, event_statuses, roles};
use sea_orm::prelude::*;
use sea_orm::ActiveValue::Set;
use sea_orm::{ConnectionTrait, DatabaseConnection, Statement};
use std::fs::File;
use std::io::BufReader;

pub async fn load_roles_from_csv(
    db: &DatabaseConnection,
    schema_name: &str,
    csv_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let set_schema = format!("SET search_path TO {}, public", schema_name);
    let stmt = Statement::from_string(db.get_database_backend(), set_schema);
    db.execute(stmt).await?;

    let file = File::open(csv_path)?;
    let reader = BufReader::new(file);
    let mut csv_reader = ReaderBuilder::new().has_headers(true).from_reader(reader);
    // let mut csv_reader = csv::Reader::from_reader(reader);

    for result in csv_reader.deserialize() {
        let record: roles::Model = result?;
        let role = roles::ActiveModel {
            id: Set(record.id),
            name: Set(record.name),
        };
        role.insert(db).await?;
    }

    Ok(())
}

pub async fn load_categories_from_csv(
    db: &DatabaseConnection,
    schema_name: &str,
    csv_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let set_schema = format!("SET search_path TO {}, public", schema_name);
    let stmt = Statement::from_string(db.get_database_backend(), set_schema);
    db.execute(stmt).await?;

    let file = File::open(csv_path)?;
    let reader = BufReader::new(file);
    let mut csv_reader = csv::Reader::from_reader(reader);

    for result in csv_reader.deserialize() {
        let record: categories::Model = result?;
        let category = categories::ActiveModel {
            id: Set(record.id),
            name: Set(record.name),
        };
        category.insert(db).await?;
    }

    Ok(())
}

pub async fn load_event_statuses_from_csv(
    db: &DatabaseConnection,
    schema_name: &str,
    csv_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let set_schema = format!("SET search_path TO {}, public", schema_name);
    let stmt = Statement::from_string(db.get_database_backend(), set_schema);
    db.execute(stmt).await?;

    let file = File::open(csv_path)?;
    let reader = BufReader::new(file);
    let mut csv_reader = csv::Reader::from_reader(reader);

    for result in csv_reader.deserialize() {
        let record: event_statuses::Model = result?;
        let event_status = event_statuses::ActiveModel {
            id: Set(record.id),
            name: Set(record.name),
        };
        event_status.insert(db).await?;
    }

    Ok(())
}
