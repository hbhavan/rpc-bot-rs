use sea_orm::{DatabaseConnection, DbErr};
use std::env;

pub async fn migrate() -> Result<(), DbErr> {
    println!("Migrations executing");
    let migration_result = apply_migrations().await;

    migration_result
        .map(|_| println!("Migrations successfully applied"))
}

pub async fn apply_migrations() -> Result<(), DbErr> {
    println!("Applying migrations");
    let db = get_db().await?;

    let reg = db.get_schema_registry(module_path!().split("::").next().unwrap());
    reg.apply(&db).await?;

    println!("Migrations applied");

    Ok(())
}

pub async fn get_db() -> Result<DatabaseConnection, DbErr>  {
    println!("Connecting to db");

    let conn_str = env::var("DATABASE_URL")
        .map_err(|e| DbErr::Custom(e.to_string()))?;

    let db = &sea_orm::Database::connect(conn_str).await?;

    println!("Retrieved db connection");

    Ok(db.clone())
}

pub mod entities;

//pub use entities::*;
