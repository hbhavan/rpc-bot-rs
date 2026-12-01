use std::time::Instant;


pub fn refresh_from_timestamp(
    latest_update: &mut Instant,
    timestamp: Instant,
    on_refresh: impl FnOnce()
) {
    if timestamp.duration_since(*latest_update).as_secs() > 0 {
        *latest_update = Instant::now();
        on_refresh()
    } 
}

