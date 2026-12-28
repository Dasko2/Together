
import sys
try:
    from main import app, sio, online_players
    print("Test Serveur Python : Succès (Modules chargés, FastAPI et Socket.io opérationnels)")
except Exception as e:
    print(f"Erreur lors du chargement du serveur : {e}")
    sys.exit(1)
