use std::sync::Arc;

use periodically::{AsyncTask,Scheduler};
use poise::CreateReply;
use serenity::{builder::EditMessage, model::{user::User}};
use tokio::sync::watch::Sender;

use super::*;
use crate::{constants::*, data::{BotContext, BotError, Game, GameContext, LogTick, TickAdvance, job, observer::{Notification::Job, Observer}}, games::WeightedRarity, handlers::slash_commands::gamba::GambaInfoOption, util::VecExtensions};

struct LootPoolRefresh{
    timestamp: Arc<Mutex<Instant>>,
    bot_ctx: Arc<BotContext>
}
struct DailyRefresh{
    timestamp: Arc<Mutex<Instant>>,
    bot_ctx: Arc<BotContext>
}

impl AsyncTask for LootPoolRefresh {
    async fn run(&self) {
        let now = Instant::now();

        self.bot_ctx.observer().emit(Job {
            job_name: String::from("Loot Pool Refresh"),
            data: format!("{:?}", now)
        });
        let mut timestamp = self.timestamp
            .lock()
            .unwrap();

        *timestamp = now;
    }
}

impl AsyncTask for DailyRefresh {
    async fn run(&self) {
        let now = Instant::now();

        self.bot_ctx.observer().emit(Job {
            job_name: String::from("Daily Refresh"),
            data: format!("{:?}", now)
        });

        let mut timestamp = self.timestamp
            .lock()
            .unwrap();

        *timestamp = now
    }
}

impl Gamba { }

impl Game<GambaData, GambaState> for Gamba {
    fn new(bot_ctx: Arc<BotContext>) -> Self {
        let mut scheduler = Scheduler::tokio_scheduler_with_current();

        let now = Arc::new(Mutex::new(Instant::now()));
        let daily_refresh_timestamp = Arc::clone(&now);
        let loot_pool_refresh_timestamp = Arc::clone(&now);

        scheduler.add_async_task(
            LootPoolRefresh {
                timestamp: loot_pool_refresh_timestamp.clone(),
                bot_ctx: bot_ctx.clone()
            }, 
            periodically::CronSchedule::from_cron_str("0 0 * * * *")
                .expect(GAMBA_ERR_INVALID_LOOT_POOL_REFRESH_CRON.into()));

        scheduler.add_async_task(
            DailyRefresh {
                timestamp: daily_refresh_timestamp.clone(),
                bot_ctx: bot_ctx.clone()
            }, 
            periodically::CronSchedule::from_cron_str("0 0 0 * * *")
                .expect(GAMBA_ERR_INVALID_DAILY_REFRESH_CRON.into()));

        Self {
            daily_refresh_timestamp,
            loot_pool_refresh_timestamp
        }
    }

    fn get_events(_: Sender<CreateReply>, bot_ctx: Arc<BotContext>) -> Vec<Box<dyn TickAdvance<GambaData, GambaState>>> {
        vec![ Box::new(LogTick(bot_ctx.observer())) ]
    }

    fn game_type() -> crate::data::GameType {
        crate::data::GameType::Temporary(Duration::from_secs(GAMBA_DURATION_SECONDS))
    }

    fn initialize_state(&self,
        _game_data: &GambaData,
        bot_ctx: Arc<BotContext>
    ) -> GambaState {
        let loot_pool = LootBox::generate_loot_pool(bot_ctx.rarity_set());

        let now = Instant::now();

        GambaState {
            loot_pool,
            last_loot_pool_update: now.clone(),
            last_daily_reset_update: now.clone(),
            gamba_mode: GambaMode::Idle,
            pulls: HashSet::new(),
            claims: HashSet::new(),
            dailies: HashSet::new()
        }
    }

    fn tick_duration() -> u64 {
        GAMBA_DURATION_SECONDS
    }

    fn update_frequency() -> u64 {
        BOT_EVENTS_EVERY_TICK
    }

    fn game_over(game_context: &mut GameContext<GambaData, GambaState>) -> CreateReply {
        let gamba_mode = &game_context.game_state.gamba_mode;

        let msg: String = match gamba_mode {
            GambaMode::Active { gamba_rolls: _, winners } => {
                match winners.len() {
                    0 => String::from("There were no winners"),
                    _ => winners
                        .iter()
                        .map(|w| format!("{}: {}\n", w.1.0.clone(), w.1.2))
                        .collect()
                }
            },
            GambaMode::Idle => String::from("There were no winners")
        };

        game_context.game_state.gamba_mode = GambaMode::Idle;

        CreateReply::default()
            .content(format!("# WINNERS\n{}", msg))
    }
}

impl GambaState {
    pub fn initiate_gamba(
        &mut self,
        user_id: &UserId,
        gamba: &Gamba,
        rarity_set: &Vec<WeightedRarity>) -> Result<EditMessage, BotError> {
        if self.is_active() {
            return Err(GAMBA_ERR_RUNNING.into());
        }

        if self.pulls.contains(user_id) {
            return Err(GAMBA_ERR_ALREADY_PULLED.into());
        }

        if self.loot_pool.len() == 0 {
            return Err(GAMBA_ERR_LOOT_POOL_EMPTY.into());
        }

        self.pulls.insert(user_id.clone());

        let gamba_pull_size = GAMBA_PULL_SIZE;

        self.refresh_loot_pool(gamba, rarity_set);

        let reactions = Reaction::reactions().pull(gamba_pull_size);
        let loot_boxes = self.loot_pool.pull(gamba_pull_size);

        let rolls = reactions
            .iter()
            .zip(loot_boxes);

        let mut gamba_rolls = HashMap::new();
        for (reaction, loot_box) in rolls {
            gamba_rolls.insert(reaction.clone(), loot_box.clone());
        }

        self.gamba_mode = GambaMode::Active { gamba_rolls, winners: HashMap::new() };

        Ok(self.render_gamba_roll())
    }

    pub fn end_gamba(&mut self) {
        self.gamba_mode = GambaMode::Idle
    }

    pub fn apply_daily(&mut self, user_id: &UserId, gamba: &Gamba) -> Result<(), BotError> {
        self.refresh_dailies(gamba);

        self.can_use_daily(user_id)
            .map(|_| {
                self.dailies.insert(user_id.clone());

                self.claims.remove(user_id);

                self.pulls.remove(user_id);
            })
    }

    fn refresh_dailies(&mut self, gamba: &Gamba) {
        let timestamp = gamba.daily_refresh_timestamp
            .lock()
            .unwrap()
            .clone();

        job::refresh_from_timestamp(
            &mut self.last_daily_reset_update,
            timestamp,
            || self.dailies = HashSet::new())
    }


    fn refresh_loot_pool(
        &mut self,
        gamba: &Gamba,
        rarity_set: &Vec<WeightedRarity>
    ) {
        let timestamp = gamba.loot_pool_refresh_timestamp
            .lock()
            .unwrap()
            .clone();

        job::refresh_from_timestamp(
            &mut self.last_loot_pool_update,
            timestamp,
            || (self.loot_pool, self.pulls, self.claims) = 
                (LootBox::generate_loot_pool(rarity_set), HashSet::new(), HashSet::new()))
    }

    pub fn is_winner(
        &mut self,
        user: &User,
        reaction: Reaction
    ) -> Result<(), BotError> {
        match self.gamba_mode {
            GambaMode::Active { ref gamba_rolls, ref mut winners } => {
                let roll = gamba_rolls
                    .get(&reaction);

                if winners.contains_key(&user.id) {
                    Err("You have already claimed".into())
                } else if winners.iter().any(|x| x.1.1 == reaction) {
                    Err("That roll has already been claimed".into())
                } else if self.claims.contains(&user.id) {
                    Err("You have already claimed during this loot pool".into())
                } else {
                    match roll {
                        Some(loot_box) => {
                            winners.insert(user.id.clone(), (user.name.clone(), reaction, loot_box.clone()));
                            self.claims.insert(user.id);

                            Ok(())
                        },
                        None => {
                            Err("Incorrect emoji".into())
                        }
                    }
                }
            },
            GambaMode::Idle => Err("Gamba is not active".into())
        }
    }

    fn is_active(&self) -> bool {
        match self.gamba_mode {
            GambaMode::Active { gamba_rolls: _, winners: _ } => true,
            _ => false
        }
    }

    fn can_use_daily(&self, user_id: &UserId) -> Result<(), BotError> {
        if self.loot_pool.len() == 0 {
            Err(GAMBA_ERR_LOOT_POOL_EMPTY.into())
        } else if self.dailies.contains(user_id) {
            Err(GAMBA_ERR_DAILY_ALREADY_USED.into())
        } else if !self.pulls.contains(user_id) {
            Err(GAMBA_ERR_DAILY_NOT_ROLLED.into())
        } else if !self.claims.contains(user_id) {
            Err(GAMBA_ERR_DAILY_NOT_CLAIMED.into())
        } else {
            Ok(())
        }
    }

    pub fn get_info(
        &mut self, 
        gamba_info_option: GambaInfoOption,
        gamba: &Gamba,
        rarity_set: &Vec<WeightedRarity>
    ) -> String {
        match gamba_info_option {
            GambaInfoOption::LootPool => self.get_loot_pool(gamba, rarity_set),
            GambaInfoOption::NextReset => self.get_next_reset(gamba),
            GambaInfoOption::Rarities => Self::rarities(rarity_set),
            GambaInfoOption::Odds => WeightedRarity::describe_odds(rarity_set),
            GambaInfoOption::HowToPlay => Self::how_to_play(),
        }
    }

    fn get_loot_pool(
        &mut self,
        gamba: &Gamba,
        rarity_set: &Vec<WeightedRarity>
    ) -> String {
        self.refresh_loot_pool(gamba, rarity_set);

        let mut loot_pool = self.loot_pool.clone();

        loot_pool.sort_by(|x, y| x.get_weight().cmp(&y.get_weight()));

        match loot_pool.len() {
            0 => String::from("The loot pool is empty"),
            _ => loot_pool
                .iter()
                .map(|l| format!("{} ", l))
                .collect()
        }
    }

    fn get_next_reset(&self, gamba: &Gamba) -> String {
        let now = Instant::now();

        let gamba_refresh_timestamp = gamba.loot_pool_refresh_timestamp
            .lock()
            .unwrap()
            .clone();

        let seconds_passed = now
            .duration_since(gamba_refresh_timestamp)
            .as_secs();

        let minutes_passed = seconds_passed / 60;

        let minutes_left = 60 - minutes_passed;

        format!("{} minutes", minutes_left)
    }

    pub fn render_gamba_roll(&self) -> EditMessage {
        let msg = match self.gamba_mode {
            GambaMode::Active { ref gamba_rolls, winners: _ } => {
                match gamba_rolls.len() {
                    0 => String::from("There are no loot boxes left"),
                    _ => gamba_rolls
                        .iter()
                        .map(|g| { format!("`{} [ {} ]`\n", g.0, g.1) })
                        .collect()
                }
            },
            _ => String::from("Gamba is not active")
        };

        EditMessage::new().content(msg)
    }

    fn rarities(rarity_set: &Vec<WeightedRarity>) -> String {
        rarity_set
            .iter()
            .map(|r| {
                let l = LootBox::from_weighted_rarity(r.clone());

                format!("{l} - {r}\n")
            })
            .collect()
    }

    fn how_to_play() -> String {
            format!("
## Basics:\n
The loot pool refreshes every hour with ***{GAMBA_LOOT_POOL_SIZE} loot boxes***.
To initiate a roll, use the command `/gamba`. After loading, users will have ***{GAMBA_DURATION_SECONDS} seconds*** to claim one of the {GAMBA_PULL_SIZE} loot boxes pulled from the pool.
After the roll has elapsed, the loot boxes will be opened and the respective winners will be awarded points based on the rarity of the box.
To claim, use the command `/claim` and the corresponding emoji of the lootbox (ex: `/claim 🧼`).
## Rules:
A user can only claim once during each loot pool cycle. Failed attempts do not consume your claim. An additional claim can be made once a day by using `/apply_daily`.
Once a loot box in a roll has been claimed, it cannot be claimed by anyone else.
## Additional Info:
Use `/apply_daily` to reset your current roll and claim. **Only works if you have used your roll and claim.**
Use `/gamba_info` to display the current loot pool, when the next reset will occur, and the available rarities.
Use `/gamba_points` to display your current points or everyone else's points.")
    }
}
