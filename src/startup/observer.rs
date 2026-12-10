use std::sync::Arc;

use crate::data::observer::Observer;


pub fn observer_startup() -> Arc<Observer> {
    let mut observer = Observer::new();

    observer.register(|n| Observer::log_notification(n));

    observer.log("Starting up");

    Arc::new(observer)
}
