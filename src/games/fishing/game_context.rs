use poise::CreateReply;
use serenity::model::user::User;
use tokio::sync::watch::Sender;

use crate::{constants::*, data::{BotError, Game, GameContext, GameData, GameState, LogTick, TickAdvance, game}};
use super::*;

impl Fishing {
}

impl Game<FishingData, FishingState> for Fishing {
    fn new() -> Self {
        Self 
    }

    fn get_events(tx: Sender<CreateReply>) -> Vec<Box<dyn TickAdvance<FishingData, FishingState>>> {
        vec![
            Box::new(MoveFish),
            Box::new(SpawnFish),
            Box::new(DecrementCooldowns),
            Box::new(RenderPond(tx.clone())),
        ]
    }

    fn game_type() -> game::GameType {
        game::GameType::Refreshed(600)
    }

    fn initialize_state(&self, _game_data: &FishingData) -> FishingState {
        FishingState {
            players: HashMap::new(),
            fish: HashMap::new(),
            weather: Weather::Normal,
        }
    }

    fn tick_duration() -> u64 {
        FISHING_EVENTS_TICK_DURATION
    }

    fn update_frequency() -> u64 {
        BOT_EVENTS_EVERY_TICK
    }

    fn handle_button_press(
        _game_data: &FishingData,
        game_state: &mut FishingState,
        user: &User,
        button_id: &str
    ) -> Result<(), BotError> {
        game_state.handle_button_press(&user.id, button_id)
    }

    fn game_over(game_context: &mut GameContext<FishingData, FishingState>) -> CreateReply {
        let game_data = game_context.game_data();

        let pond = game_context.game_state.render_pond(&game_data);

        game_context.game_state = FishingState::default();

        CreateReply::default()
            .content(format!("# [GAME HAS ENDED]\n{}", pond))
            .components(vec![])
    }
}

impl GameData for FishingData { }

impl Default for FishingData {
    fn default() -> Self {
        Self {
            width: FISHING_GAME_WIDTH,
            height: FISHING_GAME_HEIGHT
        }
    }
}

impl FishingState {
    pub fn handle_button_press(
        &mut self,
        user_id: &UserId,
        button_id: &str
    ) -> Result<(), BotError> {
        let fish: Vec<(FishId, (usize, usize))> = self.fish
            .iter()
            .map(|f| (f.0.clone(), f.1.position))
            .collect();

        let player = self.players.get_mut(user_id); 

        let fish_id: Result<Option<FishId>, BotError> = {
            if let Some(p) = player {
                let result = p.handle_button_press(button_id);

                match result {
                    Ok(player_state) => {
                        let fish = match p.player_state {
                            PlayerState::Cast(y) if 
                                button_id == REEL_LURE &&
                                let Some(f) = fish.iter().find(|f| f.1 == (p.position, y)) => {
                                println!("Player {} caught fish {}", p.name, f.0);

                                Some(f.0)
                            },
                            _ => None
                        };

                        p.player_state = player_state;

                        Ok(fish)
                    },
                    Err(e) => Err(e)
                }
            } else {
                Err(format!("Type `/join_fishing` to start fishing!").into())
            }
        };

        if let Ok(Some(f)) = fish_id {
            self.fish.remove(&f);
        }

        fish_id
            .map(|_| ())
    }


    pub fn add_player(&mut self, user: &User) -> Result<(), BotError> {
        match self.players.get_mut(&user.id) {
            Some(p) if let PlayerState::Absent(0) = p.player_state => {
                p.player_state = PlayerState::Idle;
                Ok(())
            },
            Some(p) if let PlayerState::Absent(x) = p.player_state => Err(format!("You must wait {} seconds before joining again", x).into()),
            Some(_) => Err("You are already fishing".into()),
            None => Player::from_user(user, self)
                .map(|player| {
                    self.players.insert(user.id, player);

                    ()
                })
        }

    }

    pub fn remove_player(&mut self, user_id: &UserId) -> Result<(), BotError> {
        match self.players.get_mut(&user_id) {
            Some(p) => {
                p.player_state = PlayerState::Absent(FISHING_COOLDOWN_LENGTH);
                Ok(())
            },
            None => Err("User is not currently fishing. Type `/join_fishing` to join.".into())
        }
    }

    pub fn remove_fish(&mut self, fish_id: &FishId) -> Result<(), BotError> {
        match self.fish.remove(&fish_id) {
            Some(_) => Ok(()),
            None => Err(format!("Could not remove fish {}", fish_id).into())
        }
    }

    pub fn used_colors(&self) -> Vec<PlayerColor> {
        self.players
            .iter()
            .map(|p| p.1.color.clone())
            .collect()
    }

    pub fn used_positions(&self) -> Vec<usize> {
        self.players
            .iter()
            .map(|p| p.1.position)
            .collect()
    }

    pub fn render_pond(&self, game_data: &FishingData) -> String {
        let str = |tiles: &[Tile]| -> String {
            tiles
                .iter()
                .map(|t| t.to_string())
                .collect()
        };

        let rows: Vec<String> = vec![
            self.top_row(game_data),
            self.air(game_data),
            self.players(game_data),
            self.water(game_data),
        ].concat()
            .chunks(game_data.width)
            .map(|ts| {
                let mut s = str(ts);
                s.push('\n');

                s
            })
            .collect();

        vec![vec![self.list_players()], rows, vec![String::from("(type `/join_fishing` to join)")]]
            .concat()
            .concat()
    }

    fn list_players(&self) -> String {
        let mut s: String = self.players
            .iter()
            .map(|p| {
                let symbol = &p.1.color.to_string();
                let name = &p.1.name;

                format!("{}: {} ", symbol, name)
            })
            .collect();

        s.push('\n');

        s
    }

    fn top_row(&self, game_data: &FishingData) -> Vec<Tile> {
        let mut row: Vec<Tile> = (0..game_data.width - 1)
            .into_iter()
            .map(|_| Tile::Air)
            .collect();

        row.push(Tile::Weather(self.weather.clone()));

        row
    }

    fn air(&self, game_data: &FishingData) -> Vec<Tile> {
        let row: Vec<Tile> = (0..(game_data.width * (FISHING_AIR_HEIGHT - 1)) )
            .into_iter()
            .map(|_| Tile::Air)
            .collect();

        row
    }

    fn players(&self, game_data: &FishingData) -> Vec<Tile> {
        let row: Vec<Tile> = (0..game_data.width)
            .into_iter()
            .map(|i| match self.players.iter().find(|p| p.1.position == i) {
                Some((u, p)) => Tile::Player(u.clone(), p.color.clone()),
                None => Tile::Air
            })
            .collect();

        row
    }

    fn water(&self, game_data: &FishingData) -> Vec<Tile> {
        let row: Vec<Tile> = (0..(game_data.width * FISHING_WATER_HEIGHT))
            .into_iter()
            .map(|i| {
                let position = (i % game_data.width, i / game_data.width);

                match (self.has_fish(position), self.has_line(position), self.has_lure(position)) {
                    (Some(f), _, Some((u, _))) => Tile::LureWithFish(u.clone(), f.1.fish_type.clone()),
                    (Some(f), _, None) => Tile::Fish(f.1.fish_type.clone()),
                    (None, Some(_), None) => Tile::Line,
                    (None, _, Some((u, _))) => Tile::Lure(u.clone()),
                    (None, None, None) => Tile::Water
                }
            })
            .collect();

        row
    }

    fn has_fish(&self, position: (usize, usize)) -> Option<(&FishId, &Fish)> {
        self.fish.iter().find(|f| f.1.position == (position.0, position.1))
    }

    fn has_line(&self, position: (usize, usize)) -> Option<(&UserId, &Player)> {
        self.players.iter().find(|p| 
            p.1.position == position.0 && match p.1.player_state {
                PlayerState::Cast(y) if y > position.1 => true,
                _ => false
            })
    }

    fn has_lure(&self, position: (usize, usize)) -> Option<(&UserId, &Player)> {
        self.players.iter().find(|p| 
            p.1.position == position.0 && match p.1.player_state {
                PlayerState::Cast(y) if position.1 == y => true,
                _ => false
            })
    }
}

impl GameState for FishingState { }

impl Default for FishingState {
    fn default() -> Self {
        Self {
            players: HashMap::new(),
            fish: HashMap::new(),
            weather: Weather::Normal,
        }
    }
}

