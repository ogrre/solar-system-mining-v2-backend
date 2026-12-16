# Solar System Mining — backend

Backend de l’alpha, généré avec le CLI officiel depuis [Laravel Rust](https://laravel.com/rust/docs). L’application et son worker tournent en conteneurs Docker. Le frontend final sera un projet séparé lancé avec Bun ; le starter officiel contient encore son interface Inertia/React de démonstration, compilée dans l’image.

## Démarrage local

Prérequis : Docker Compose v2. Le fichier `.env` est fourni localement par le générateur ; sur un nouveau clone, créer ce fichier depuis `.env.example`.

```sh
docker compose up -d --build
docker compose ps
```

Compose construit l’image Laravel Rust, exécute les migrations, puis démarre l’API et son worker avec PostgreSQL, Redis et Kafka.

| Service | Adresse depuis l’hôte | Adresse depuis le réseau Compose |
| --- | --- | --- |
| API Laravel Rust | `http://localhost:8000` | `http://app:8000` |
| PostgreSQL | `127.0.0.1:5432` | `postgres:5432`; local credentials `postgres` / `local_dev_only`, base `laravel` |
| Redis | `127.0.0.1:6379` | `redis:6379` |
| Kafka | `localhost:9092` | `kafka:19092` |

Les identifiants PostgreSQL et le mot de passe de `.env.example` sont réservés au développement local. Kafka tourne en mode KRaft mono-nœud ; sa connexion au code de jeu reste à implémenter.

Afficher les logs :

```sh
docker compose logs -f app worker
```

Arrêter les conteneurs sans effacer les données :

```sh
docker compose down
```

Effacer aussi les données locales :

```sh
docker compose down -v
```
