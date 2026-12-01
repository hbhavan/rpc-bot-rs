pub const GAMBA_LOOT_POOL_SIZE: usize = 45;
pub const GAMBA_PULL_SIZE: usize = 3;
pub const GAMBA_DURATION_SECONDS: u64 = 15;
pub const GAMBA_DAILY_DURATION_SECONDS: u64 = 60 * 60 * 24;
pub const GAMBA_LOOT_POOL_DURATION_SECONDS: u64 = 60 * 60;

pub const GAMBA_ERR_NOT_RUNNING: &str = "Gamba is not running. Type `/gamba` to initiate gamba";
pub const GAMBA_ERR_DAILY_ALREADY_USED: &str = "You have already reset your daily";
pub const GAMBA_ERR_DAILY_NOT_ROLLED: &str = "You have not used your roll yet";
pub const GAMBA_ERR_DAILY_NOT_CLAIMED: &str = "You have not used your claim yet";
pub const GAMBA_ERR_INVALID_LOOT_POOL_REFRESH_CRON: &str = "Invalid loot pool refresh cron tab";
pub const GAMBA_ERR_INVALID_DAILY_REFRESH_CRON: &str = "Invalid daily refresh cron tab";
pub const GAMBA_ERR_RUNNING: &str = "There is a gamba already running";
pub const GAMBA_ERR_ALREADY_PULLED: &str = "You have already pulled during this rotation";
pub const GAMBA_ERR_LOOT_POOL_EMPTY: &str = "Loot pool is empty";

