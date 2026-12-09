use std::sync::Arc;

use crate::{data::observer::Observer, services::db};
use sea_orm::DbErr;

pub async fn migrate(observer: Arc<Observer>) -> Result<(), DbErr> {
    db::migrate(observer).await
}
