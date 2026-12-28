import socketio
from fastapi import FastAPI
import uvicorn
import sqlite3
import json

# --- CONFIGURATION BASE DE DONNÉES ---
DB_PATH = "together.db"

def init_db():
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    # Table des utilisateurs
    c.execute('''CREATE TABLE IF NOT EXISTS users 
                 (uuid TEXT PRIMARY KEY, username TEXT, badge TEXT, cosmetic TEXT)''')
    # Table des amis (bidirectionnelle)
    c.execute('''CREATE TABLE IF NOT EXISTS friends 
                 (user_uuid TEXT, friend_uuid TEXT, status TEXT, 
                  UNIQUE(user_uuid, friend_uuid))''')
    conn.commit()
    conn.close()

init_db()

# --- CONFIGURATION SERVEUR ---
sio = socketio.AsyncServer(async_mode='asgi', cors_allowed_origins='*')
app = FastAPI()
app_combined = socketio.ASGIApp(sio, app)

# Suivi des joueurs connectés {sid: {uuid, username}}
online_players = {}
# Mapping UUID -> sid pour retrouver un ami facilement
uuid_to_sid = {}

# --- ÉVÉNEMENTS SOCKET.IO ---

@sio.event
async def connect(sid, environ):
    print(f"Connexion Socket : {sid}")

@sio.event
async def login(sid, data):
    uuid = data.get('uuid')
    username = data.get('username')
    
    if not uuid or not username:
        return {"status": "error", "message": "Missing credentials"}

    # Enregistrement en DB si nouveau
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute("INSERT OR IGNORE INTO users (uuid, username, badge, cosmetic) VALUES (?, ?, ?, ?)", 
              (uuid, username, "None", "None"))
    # Mise à jour du pseudo si il a changé
    c.execute("UPDATE users SET username = ? WHERE uuid = ?", (username, uuid))
    
    # Récupération des infos (badge, cosmétiques)
    c.execute("SELECT badge, cosmetic FROM users WHERE uuid = ?", (uuid,))
    user_info = c.fetchone()
    
    # Récupération de la liste d'amis
    c.execute("SELECT friend_uuid FROM friends WHERE user_uuid = ? AND status = 'accepted'", (uuid,))
    friends_list = [row[0] for row in c.fetchall()]
    conn.commit()
    conn.close()

    online_players[sid] = {'uuid': uuid, 'username': username}
    uuid_to_sid[uuid] = sid
    
    print(f"[LOGIN] {username} ({uuid}) est en ligne.")

    # Notifier les amis connectés
    for friend_uuid in friends_list:
        if friend_uuid in uuid_to_sid:
            friend_sid = uuid_to_sid[friend_uuid]
            await sio.emit('friend_online', {'uuid': uuid, 'username': username}, room=friend_sid)

    return {
        "status": "success", 
        "badge": user_info[0], 
        "cosmetic": user_info[1],
        "friends": friends_list
    }

@sio.event
async def send_emote(sid, data):
    player = online_players.get(sid)
    if player:
        # Diffuser l'emote à tous (ou filtrer par amis uniquement si besoin)
        await sio.emit('emote_receive', {
            'uuid': player['uuid'],
            'emote_id': data.get('emote_id')
        })

@sio.event
async def send_invite(sid, data):
    # data: {target_uuid, world_id, world_ip}
    sender = online_players.get(sid)
    target_uuid = data.get('target_uuid')
    
    if sender and target_uuid in uuid_to_sid:
        target_sid = uuid_to_sid[target_uuid]
        await sio.emit('receive_invite', {
            'from_uuid': sender['uuid'],
            'from_username': sender['username'],
            'world_id': data.get('world_id'),
            'world_ip': data.get('world_ip')
        }, room=target_sid)

@sio.event
async def add_friend(sid, data):
    # data: {target_uuid}
    sender = online_players.get(sid)
    target_uuid = data.get('target_uuid')
    
    if sender:
        conn = sqlite3.connect(DB_PATH)
        c = conn.cursor()
        # On ajoute l'amitié (pour l'instant automatique pour le dev, normalement demande d'ami)
        c.execute("INSERT OR IGNORE INTO friends (user_uuid, friend_uuid, status) VALUES (?, ?, 'accepted')", 
                  (sender['uuid'], target_uuid))
        c.execute("INSERT OR IGNORE INTO friends (user_uuid, friend_uuid, status) VALUES (?, ?, 'accepted')", 
                  (target_uuid, sender['uuid']))
        conn.commit()
        conn.close()
        return {"status": "success"}

@sio.event
async def disconnect(sid):
    player = online_players.pop(sid, None)
    if player:
        uuid = player['uuid']
        uuid_to_sid.pop(uuid, None)
        print(f"[LOGOUT] {player['username']} est parti.")
        
        # Notifier ses amis
        conn = sqlite3.connect(DB_PATH)
        c = conn.cursor()
        c.execute("SELECT friend_uuid FROM friends WHERE user_uuid = ? AND status = 'accepted'", (uuid,))
        friends = [row[0] for row in c.fetchall()]
        conn.close()
        
        for f_uuid in friends:
            if f_uuid in uuid_to_sid:
                await sio.emit('friend_offline', {'uuid': uuid}, room=uuid_to_sid[f_uuid])

if __name__ == "__main__":
    uvicorn.run(app_combined, host="0.0.0.0", port=10000)
