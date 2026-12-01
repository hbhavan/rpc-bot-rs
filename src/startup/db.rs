use crate::services::db;
use sea_orm::DbErr;

pub async fn migrate() -> Result<(), DbErr> {
    db::migrate().await
}
