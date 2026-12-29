# Together 🤝

![Logo](together-sunrise/icon.png)

**Together** est un mod multiplateforme innovant conçu pour unifier l'expérience de jeu entre **Sunrise** (Minecraft Java réécrit en Rust) et **Minecraft Java Edition** (via Fabric).

Jouez avec vos amis, peu importe leur version du jeu !

## ✨ Fonctionnalités

- **Interconnexion Totale** : Communiquez et interagissez entre Sunrise et Java.
- **Système d'Amis** : Liste d'amis globale avec indicateur de présence en ligne.
- **Emotes Synchronisées** : Exprimez-vous avec des emotes visibles par tous les utilisateurs du mod, même sur des serveurs tiers.
- **Quick Join** : Rejoignez le monde d'un ami en un seul clic via le relais sécurisé.
- **Cosmétiques & Badges** : Personnalisez votre apparence avec des cosmétiques exclusifs et un badge distinctif à côté de votre pseudo.

## 🛠️ Architecture

Le projet se divise en deux composants principaux :
1. **Together-Sunrise** : Implémentation native en Rust utilisant le SDK Sunrise.
2. **Together-Java** : Mod Fabric pour Minecraft Java Edition.

*Note : Le serveur de relais (Backend) est géré de manière centralisée pour assurer la stabilité et la sécurité des connexions.*

## 🚀 Installation & Build

Le projet utilise les **GitHub Actions** pour fournir des builds automatiques à chaque mise à jour.

- Pour **Java (Fabric)** : Utilisez le JAR généré dans les artefacts de build.
- Pour **Sunrise** : Utilisez le fichier `.smod` généré.

### Compilation manuelle

#### Java
```bash
cd together-java
./gradlew build
```

#### Sunrise
```bash
cd together-sunrise
cargo sunrise-mod build
```

## 📜 Licence & Crédits

Développé par **Dasko** avec l'aide de **Hermes**.
Ce projet est destiné à la communauté Sunrise et Minecraft.
