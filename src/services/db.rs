use sea_orm::{DatabaseConnection, DbErr};
use std::{env, sync::Arc};

use crate::data::observer::{self, Observer};

pub async fn migrate(observer: Arc<Observer>) -> Result<(), DbErr> {
    observer.log("Applying migrations");

    let migration_result = apply_migrations(observer.clone()).await;

    migration_result
        .map(|_| observer.log("Migrations applied successfully"))
}

pub async fn apply_migrations(observer: Arc<Observer>) -> Result<(), DbErr> {
    let db = get_db(observer.clone()).await?;

    let reg = db.get_schema_registry(module_path!().split("::").next().unwrap());
    reg.apply(&db).await?;

    observer.log("Migrations applied");

    Ok(())
}

pub async fn get_db(observer: Arc<Observer>) -> Result<DatabaseConnection, DbErr>  {
    observer.log("Connecting to db");

    let conn_str = env::var("DATABASE_URL")
        .map_err(|e| DbErr::Custom(e.to_string()))?;

    let db = &sea_orm::Database::connect(conn_str).await?;

    observer.log("Connecting to db");

    Ok(db.clone())
}

pub mod entities;

//pub use entities::*;
