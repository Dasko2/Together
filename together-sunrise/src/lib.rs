use sunrise_sdk::prelude::*;
use rust_socketio::{ClientBuilder, Payload, RawClient};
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
    emote_id: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct FriendData {
    uuid: String,
    username: String,
}

#[sunrise_mod]
fn init() {
    println!("Together Mod (Sunrise) loading...");
    
    // Initialisation des données locales (Normalement récupérées du client Sunrise)
    {
        let mut state = STATE.lock().unwrap();
        state.my_uuid = "user-uuid-placeholder".to_string(); // À remplacer par l'API Sunrise
        state.my_username = "Player".to_string();
    }

    // Configuration des callbacks Socket.io\n
    // Callback pour recevoir une invitation
    let on_invite = |payload: Payload, _| {
        if let Payload::Json(data) = payload {
            let from_username = data["from_username"].as_str().unwrap_or("Inconnu");
            let world_ip = data["world_ip"].as_str().unwrap_or("");
            
            println!("INVITATION REÇUE de {} pour rejoindre {}", from_username, world_ip);
            
            // Logique Sunrise pour rejoindre un serveur :
            // Dans le SDK Sunrise, on utiliserait une commande interne pour changer de monde.
            println!("Tentative de connexion au monde Java à l'adresse : {}", world_ip);
            
            // SIMULATION : Commande de join
            // execute_command(&format!("/join {}", world_ip));
        }
    };

    let on_emote = |payload: Payload, _| {
        if let Payload::Json(data) = payload {
            if let Ok(emote) = serde_json::from_value::<EmoteData>(data) {
                println!("Ami {} fait l'emote: {}", emote.uuid, emote.emote_id);
                // Ici on appellerait une fonction de rendu d'emote du SDK
            }
        }
    };

    let on_friend_online = |payload: Payload, _| {
        if let Payload::Json(data) = payload {
            if let Ok(friend) = serde_json::from_value::<FriendData>(data) {
                println!("Ami en ligne: {}", friend.username);
                let mut state = STATE.lock().unwrap();
                state.friends_online.push(friend.uuid);
            }
        }
    };

    // Connexion au serveur
    let client = ClientBuilder::new("https://together-server.onrender.com")
        .on("emote_receive", on_emote)
        .on("friend_online", on_friend_online)\n        .on("receive_invite", on_invite)
        .on("connect", |_, _| {
            println!("Connecté au serveur Together!");
            let mut state = STATE.lock().unwrap();
            state.is_connected = true;
            // On s'enregistre immédiatement après la connexion
        })
        .connect();

    if let Ok(c) = client {
        // Enregistrement (Login)
        let login_data = {
            let state = STATE.lock().unwrap();
            json!({"uuid": state.my_uuid, "username": state.my_username})
        };
        let _ = c.emit("login", login_data);
    }
}

// API Publique pour déclencher des actions depuis le jeu
pub fn trigger_emote(emote_id: &str) {
    let state = STATE.lock().unwrap();
    if state.is_connected {
        // Logique pour émettre l'emote via le client socket
        println!("Envoi de l'emote: {}", emote_id);
    }
}

pub fn invite_friend(friend_uuid: &str, world_ip: &str) {
    println!("Invitation envoyée à {} pour le monde {}", friend_uuid, world_ip);
    // Emission de l'event 'send_invite'
}
