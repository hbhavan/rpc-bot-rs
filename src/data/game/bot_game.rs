use std::{sync::MutexGuard, time::Instant};

use serenity::{builder::EditMessage, http::Http, model::id::{ChannelId, MessageId}};
use tokio::sync::watch::{self, Receiver};

use super::*;
use crate::{constants::{BOT_GAME_ERR_GAME_NOT_FOUND, BOT_GAME_ERR_GAME_NOT_OVER}, data::*};

impl<G, D, S> BotGame<G, D, S>
where 
    G: Game<D, S>,
    D: GameData + 'static,
    S: GameState + 'static,
{
    pub fn new(bot_ctx: Arc<BotContext>) -> Self {
        Self {
            game: G::new(bot_ctx),
            games: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn game(&self) -> &G {
        &self.game
    }

    pub fn games(&self) -> MutexGuard<'_, HashMap<GuildId, GameInstance<D, S>>> {
        self.games
            .lock()
            .unwrap()
    }

    pub fn _apply<T>(
        &self,
        guild_id: &GuildId,
        f: impl FnOnce(&mut GameInstance<D, S>) -> T
    ) -> Result<T, BotError> {
        match self.games
            .lock()
            .unwrap()
            .get_mut(guild_id) {
            Some(g) => Ok(f(g)),
            None => Err(BOT_GAME_ERR_GAME_NOT_FOUND.into())
        }
    }

    pub fn new_instance(
        &self,
        bot_ctx: Arc<BotContext>
    ) -> GameInstance<D, S> {
        let game_data = D::default();
        let game_state = self.game.initialize_state(
            &game_data,
            bot_ctx);

        let now = Instant::now();

        let game_context = Arc::new(Mutex::new(GameContext {
            game_data,
            game_state,
            last_updated: now
        }));

        let (tx, _) = watch::channel(CreateReply::default());

        GameInstance {
            game_context,
            game_receiver: None,
            game_loop: None,
            sender: tx
        }
    }

    pub fn running_instance(
        &self,
        ctx: Context<'_>,
        channel_id: ChannelId,
        message_id: MessageId
    ) -> GameInstance<D, S> {
        let bot_ctx = ctx.data().bot_context();

        let game_data = D::default();
        let game_state = self.game.initialize_state(&game_data, bot_ctx.clone());

        let now = Instant::now();

        let game_context = Arc::new(Mutex::new(GameContext {
            game_data,
            game_state,
            last_updated: now
        }));

        let task_context = Arc::clone(&game_context);

        let http = ctx.serenity_context().http.clone();
        let (tx, rx) = watch::channel(CreateReply::default());

        let game_receiver = Self::spawn_message_receiver(
            http.clone(), 
            channel_id,
            message_id,
            rx);

        let game_loop = Self::create_game_loop(
            tx.clone(),
            task_context,
            G::game_type(),
            bot_ctx.clone());

        GameInstance {
            game_context,
            game_receiver: Some(game_receiver),
            game_loop: Some(game_loop),
            sender: tx
        }
    }

    pub fn restart(
        &self,
        game_instance: &mut GameInstance<D, S>,
        ctx: Context<'_>,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<(), BotError> {
        if game_instance.is_running() {
            return Err(BOT_GAME_ERR_GAME_NOT_OVER.into());
        }

        let (tx, rx) = watch::channel(CreateReply::default());
        let http = ctx.serenity_context().http.clone();
        let bot_ctx = ctx.data().bot_context();

        game_instance.sender = tx.clone();

        let game_receiver = Self::spawn_message_receiver(
            http, 
            channel_id, 
            message_id,
            rx);

        game_instance.game_receiver = Some(game_receiver);

        game_instance.game_loop = Some(Self::create_game_loop(
            tx,
            game_instance.game_context.clone(),
            G::game_type(),
            bot_ctx));

        Ok(())
    }

    pub fn end_game(
        &self,
        guild_id: GuildId
    ) -> Result<(), BotError> {
        match self.games
            .lock()
            .unwrap()
            .get(&guild_id) {
            Some(g) => {
                g.end();

                Ok(())
            },
            None => Err(BOT_GAME_ERR_GAME_NOT_FOUND.into())
        }
    }

    fn create_game_loop(
        tx: Sender<CreateReply>,
        task_context: Arc<Mutex<GameContext<D, S>>>,
        game_type: GameType,
        bot_ctx: Arc<BotContext>
    ) -> JoinHandle<()> {
        let mut events = G::get_events(tx.clone(), bot_ctx);

        task_context
            .lock()
            .unwrap()
            .last_updated = Instant::now();

        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(1));
            let mut tick = 0;

            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Burst);
            ticker.tick().await;

            while game_type.running(
                task_context
                    .lock()
                    .unwrap().last_updated,
                    tick
            ) {
                ticker.tick().await;

                task_context
                    .lock()
                    .unwrap()
                    .advance_tick(&mut events, &mut tick);

                tokio::time::sleep(Duration::from_secs(G::update_frequency())).await;
            }

            tx.send_replace(G::game_over(
                &mut task_context
                    .lock()
                    .unwrap()));
        })
    }

    fn spawn_message_receiver(
        http: Arc<Http>,
        channel_id: ChannelId,
        message_id: MessageId,
        mut rx: Receiver<CreateReply>
    ) -> JoinHandle<()> {
        tokio::spawn(async move {
            while rx.changed().await.is_ok() {
                let reply = rx
                    .borrow_and_update()
                    .clone()
                    .reply(false);

                if let Err(e) = channel_id
                    .edit_message(
                        &http, 
                        message_id, 
                        reply.to_prefix_edit(EditMessage::default())).await {
                    eprintln!("Could not update message: {e}")
                }

                tokio::time::sleep(Duration::from_secs(MESSAGE_UPDATE_FREQUENCY)).await;
            }
        })
    }
}

impl<D: GameData, S: GameState> GameInstance<D, S> {
    pub fn is_running(&self) -> bool {
        match self.game_loop {
            Some(ref game_loop) => !game_loop.is_finished(),
            None => false
        }
    }

    pub fn end(&self) {
        if let Some(ref game_receiver) = self.game_receiver {
            game_receiver.abort();
        }

        if let Some(ref game_loop) = self.game_loop {
            game_loop.abort();
        }
    }
}

impl<D: GameData, S: GameState> GameContext<D, S> {
    pub fn interact<R>(
        &mut self,
        interaction: impl FnOnce(&mut Self) -> R
    ) -> R {
        self.last_updated = Instant::now();

        interaction(self)
    }

    pub fn game_data(&self) -> &D {
        &self.game_data
    }

    pub fn game_over_msg(&self) -> CreateReply {
        CreateReply::default()
            .content("# Game has ended")
            .components(vec![])
    }

    fn advance_tick(
        &mut self,
        events: &mut Vec<Box<dyn TickAdvance<D, S>>>,
        tick: &mut u64
    ) {
        for evt in events {
            if *tick % evt.frequency() == 0 {
                evt.on_tick(
                    &self.game_data,
                    &mut self.game_state,
                    &tick);
            }
        }

        *tick += 1;
    }
}

impl GameType {
    pub fn running(
        &self,
        last_updated: Instant,
        tick: u64,
    ) -> bool {
        match self {
            GameType::Temporary(d) => tick + 1 <= d.as_secs(),
            GameType::Refreshed(threshhold) => Instant::now()
                .duration_since(last_updated)
                .as_secs() < *threshhold
        }
    }
}
