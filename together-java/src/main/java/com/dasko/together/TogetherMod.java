package com.dasko.together;

import net.fabricmc.api.ModInitializer;
import net.minecraft.client.MinecraftClient;
import net.minecraft.text.Text;
import io.socket.client.IO;
import io.socket.client.Socket;
import org.json.JSONObject;
import java.net.URI;

public class TogetherMod implements ModInitializer {
    private Socket socket;
    public static final String SERVER_URL = "https://together-server.onrender.com";

    @Override
    public void onInitialize() {
        System.out.println("Together Mod (Java/Fabric) Initializing...");

        try {
            IO.Options options = IO.Options.builder().setTransports(new String[]{"websocket"}).build();
            socket = IO.socket(URI.create(SERVER_URL), options);

            // -- ÉVÉNEMENTS RÉSEAU --

            socket.on(Socket.EVENT_CONNECT, args -> {
                System.out.println("Connected to Together Relay!");
                
                // Login automatique (simulation UUID/Pseudo pour le test)
                // Dans une version finale, on récupère MinecraftClient.getInstance().getSession()
                JSONObject loginData = new JSONObject();
                loginData.put("uuid", "java-player-uuid");
                loginData.put("username", "JavaFriend");
                socket.emit("login", loginData);
            });

            // Réception d'une invitation
            socket.on("receive_invite", args -> {
                JSONObject data = (JSONObject) args[0];
                String from = data.getString("from_username");
                String ip = data.getString("world_ip");

                // Affichage dans le chat Minecraft
                MinecraftClient client = MinecraftClient.getInstance();
                if (client.player != null) {
                    client.player.sendMessage(Text.literal("§a[Together] Invitation de " + from + " pour rejoindre: " + ip), false);
                }
            });

            // Réception d'une emote
            socket.on("emote_receive", args -> {
                JSONObject data = (JSONObject) args[0];
                String uuid = data.getString("uuid");
                String emoteId = data.getString("emote_id");
                
                System.out.println("Player " + uuid + " is doing emote: " + emoteId);
            });

            socket.on("friend_online", args -> {
                JSONObject data = (JSONObject) args[0];
                System.out.println("Friend online: " + data.getString("username"));
            });

            socket.connect();
        } catch (Exception e) {
            e.printStackTrace();
        }
    }

    // Fonction pour inviter un ami (à appeler depuis l'UI)
    public void sendInvite(String targetUuid, String worldIp) {
        JSONObject invite = new JSONObject();
        invite.put("target_uuid", targetUuid);
        invite.put("world_ip", worldIp);
        socket.emit("send_invite", invite);
    }
    
    // Fonction pour envoyer une emote
    public void sendEmote(String emoteId) {
        JSONObject data = new JSONObject();
        data.put("emote_id", emoteId);
        socket.emit("send_emote", data);
    }
}
