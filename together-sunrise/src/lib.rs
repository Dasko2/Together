use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::{Arc, Mutex};

// Structure pour stocker l'état du mod (Amis, Cosmétiques, etc.)
#[derive(Default)]
struct TogetherState {
    is_connected: bool,
    friends_online: Vec<String>,
    my_uuid: String,
    my_username: String,
}

lazy_static::lazy_static! {
    static ref STATE: Arc<Mutex<TogetherState>> = Arc::new(Mutex::new(TogetherState::default()));
}

#[derive(Serialize, Deserialize, Debug)]
struct EmoteData {
    uuid: String,
    emote_id: string,
}

#[derive(Serialize, Deserialize, Debug)]
struct FriendData {
    uuid: String,
    username: String,
}

pub fn init_mod() {
    println!("Together Mod (Sunrise) loading...");
    
    let mut state = STATE.lock().unwrap();
    state.my_uuid = "user-uuid-placeholder".to_string();
    state.my_username = "Player".to_string();
}

pub fn trigger_emote(emote_id: &str) {
    let state = STATE.lock().unwrap();
    if state.is_connected {
        println!("Envoi de l'emote: {}", emote_id);
    }
}

pub fn invite_friend(friend_uuid: &str, world_ip: &str) {
    println!("Invitation envoyée à {} pour le monde {}", friend_uuid, world_ip);
}
