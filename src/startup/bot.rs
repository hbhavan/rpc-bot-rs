use std::{collections::HashSet, env, sync::Arc, time::Duration};

use poise::{FrameworkContext};
use serenity::{builder::{CreateInteractionResponse, CreateInteractionResponseMessage}, cache::Settings, client::{ClientBuilder, FullEvent::{self, InteractionCreate, MessageDelete}}, http::HttpBuilder, model::{application::Interaction::Component, id::UserId}, prelude::*};
use crate::{data::observer::{Notification, Observer}, handlers::{message_handlers::i_saw_what_you_deleted::i_saw_what_you_deleted, ping, prefix_commands::bullshite, slash_commands::*}, util::id::user_id_from_env};

use crate::{constants::env::*, data::{BotError, BotState, bot_err}};

pub async fn bot_startup(observer: Arc<Observer>) -> Result<(), BotError> {
    observer.log("Starting bot");

    let token = env::var(BOT_TOKEN)
        .expect("Missing bot token");

    let bot_id = user_id_from_env(BOT_ID);

    let bot_owner = user_id_from_env(BOT_OWNER);

    let intents = 
        GatewayIntents::GUILD_MESSAGES | 
        GatewayIntents::DIRECT_MESSAGES |
        GatewayIntents::MESSAGE_CONTENT;

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec! [
                bullshite::bullshite(),
                // Fishing
                fishing::fishing(),
                fishing::join_fishing(),
                fishing::leave_fishing(),
                // Gamba
                gamba::gamba(),
                gamba::claim(),
                gamba::gamba_info(),
                gamba::apply_daily(),
                // Pokemon
                pokemon::pokedraw(),
                pokemon::pokedraw_by_region(),
                //pokemon::get_pokemon_species_by_id(),
                // Admin
                admin::reset_loot_pool()
            ],
            prefix_options: poise::PrefixFrameworkOptions { 
                prefix: Some(String::from("!")),
                ..Default::default()
            },
            event_handler: |ctx, event, framework, data| {
                Box::pin(event_handler(ctx, event, framework, data))
            },
            on_error: |e| {
                Box::pin(async move {
                    let msg = format!("An error occurred - {e:?}");
                    match e.ctx() {
                        Some(ctx) => ctx.data().observer().log(&msg),
                        None => eprintln!("{}", msg)
                    }

                    let opt = poise::FrameworkOptions::default();
                    let _ = e.handle(&opt).await;
                })
            },
            owners: match bot_owner {
                Some(o) => HashSet::from([o]),
                None => { 
                    println!("Bot owner not set");
                    HashSet::new()
                },
            },
            ..Default::default()
        })
        .setup(move |ctx, _, fw| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &fw.options().commands).await?;

                Ok(BotState::new(bot_id, observer.clone()))
            })
        })
        .build();

    let mut cache_settings = Settings::default();
    cache_settings.max_messages = 20;
    cache_settings.cache_users = true;

    ClientBuilder::new(&token, intents)
        .event_handler(ping::Ping)
        .cache_settings(cache_settings)
        .framework(framework).await?
        .start().await?;

    Ok(())
}

async fn event_handler(
    ctx: &Context,
    event: &FullEvent,
    _framework: FrameworkContext<'_, BotState, BotError>,
    data: &BotState) -> Result<(), BotError> 
{
    let observer = data.observer();

    if let InteractionCreate {
        interaction: Component(press)
    } = event {
        observer.log(&format!("Handling {} for {}", press.data.custom_id, press.user.name));

        let guild_id = press.guild_id.expect("Guild id not found");

        let button_id = press.data.custom_id.clone();

        let result: Result<(), BotError> = {
            if let Some(fishing_game) = data.fishing()
                .games()
                .get(&guild_id) {
                fishing_game.game_context
                    .lock()
                    .unwrap()
                    .interact(|x| x.game_state
                        .handle_button_press(
                            &press.user.id,
                            &button_id))
            } else {
                Err("Fishing game not found".into())
            }
        };

        let rsp = match result {
            Ok(_) => CreateInteractionResponse::Acknowledge,
            Err(e) => CreateInteractionResponse::Message(CreateInteractionResponseMessage::new().content(e.to_string()).ephemeral(true))
        };

        press.create_response(ctx, rsp).await?;
    };

    if let MessageDelete { channel_id, deleted_message_id, guild_id: _ } = event {
        i_saw_what_you_deleted(ctx, channel_id, deleted_message_id, data, observer.clone()).await?;
    }

    Ok(())
}
