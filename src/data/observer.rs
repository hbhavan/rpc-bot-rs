use std::{collections::HashMap, sync::{Arc, Mutex}};

use serenity::model::{id::{ChannelId, GuildId, UserId}, user::User};

use crate::games::Rarity;

pub enum Notification {
    Command { 
        guild_id: GuildId,
        channel_id: ChannelId,
        user_id: UserId,
        user_name: String,
        command_name: String 
    },
    Job { job_name: String, data: String },
    Log(String),
    Pull { user: UserId, rarity: Rarity },
}

pub struct Observer {
    subscribers: Arc<Mutex<Vec<Box<dyn Fn(&Notification) + Send + Sync>>>>
}

impl Observer {
    pub fn new() -> Observer {
        Self {
            subscribers: Arc::new(Mutex::new(Vec::new()))
        }
    }

    pub fn register<F>(&mut self, callback: F) 
    where F: 'static + Fn(&Notification) + Send + Sync {
        self.subscribers
            .lock()
            .unwrap()
            .push(Box::new(callback));
    }

    pub fn emit(&self, notification: Notification) {
        let subscribers = self.subscribers.clone();

        tokio::spawn(async move {
            subscribers
                .lock()
                .unwrap()
                .iter()
                .for_each(|callback| callback(&notification));
        });
    }

    pub fn log<'a>(&self, log: &'a str) {
        self.emit(Notification::Log(log.to_string()));
    }

    pub fn handle_notification(notification: &Notification) {
        let now = chrono::Utc::now()
            .to_string()
            .replace(" UTC", "");

        match notification {
                Notification::Command {
                    guild_id,
                    channel_id,
                    user_id: _,
                    user_name,
                    command_name
                } => {
                    println!("{}-{}-{}-[{}] invoked command {}",
                        now,
                        guild_id,
                        channel_id,
                        user_name,
                        command_name)
                },
                Notification::Log(log) => println!("{}-{}", now, log),
                Notification::Job { job_name, data } => {
                    print!("{}-[{}] triggered with data: {}",
                        now,
                        job_name,
                        data)
                }
                Notification::Pull { user, rarity } => {
                    println!("{}-{} pulled {}", now, user, rarity)
                }
            }
    }
}
