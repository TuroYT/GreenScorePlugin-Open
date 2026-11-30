# AGENTS.md

GreenScore mesure l'empreinte carbone de la navigation web. Le dépôt contient une API Rust, un site SvelteKit et deux plugins de navigateur (Chrome et Firefox). Les tickets sont suivis dans Plane (projet PROJETGREE), le code est sur GitHub.

## Structure

| Dossier | Contenu |
|---|---|
| `backend/` | API Rust (axum 0.8, sqlx, MySQL, tower-sessions), édition 2024 |
| `frontend/` | Site SvelteKit (adapter-node), i18n dans `src/lib/i18n` |
| `plugin/chrome/`, `plugin/firefox/` | Extensions de navigateur, JS sans framework |
| `db/` | Dump du schéma et `seed.sql` (données fictives) |
| `.github/workflows/` | CI : Rust, front, Semgrep, déploiement |

Le backend suit l'enchaînement `controllers` -> `service` -> `repository` -> `models`, avec des `dto` pour les entrées et sorties. Les routes sont dans `src/router.rs`. Garder cette séparation pour tout ajout.

## Environnement local

- Versions : Rust `stable` (`backend/rust-toolchain.toml`), Node via `.nvmrc`.
- `docker compose up --build` lance MySQL 8.0 (avec le seed), l'API et le front. Compte de test : `alice@example.test` / `password123`. Pour repartir d'une base vide : `docker compose down -v`.
- Variables : copier `.env.example` en `.env`. Ne jamais versionner `.env`.
- Hooks : `pre-commit install` (config dans `.pre-commit-config.yaml`).

## Commandes

Backend (depuis `backend/`) :
- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo nextest run --all-features` : les tests d'intégration (`backend/tests/`) ont besoin d'une base MySQL et de `DATABASE_URL`. Le schéma de test est `backend/migrations/20260325091757_sql_test.sql`.

Frontend (depuis `frontend/`) :
- `npm ci`
- `npm run check` (svelte-check), `npm run lint` (ESLint), `npm test` (Vitest)

La CI exécute exactement ces commandes. Les lancer avant de pousser.

## Conventions

- Code, commentaires, messages de commit et PR en français.
- Commits au format conventionnel : `feat:`, `fix:`, `chore:`, `ci:`, `style:`. Pas d'emojis.
- Une branche par ticket, depuis un `main` à jour. Une PR par branche, avec le modèle `.github/PULL_REQUEST_TEMPLATE.md` rempli (ticket Plane, tests effectués, ce qui n'a pas été testé).
- `main` est protégé : le check « Tests & Coverage » et une revue sont obligatoires. Ne pas pousser sur `main`.
- Pas de mention d'IA dans les commits, PR et commentaires (pas de `Co-Authored-By`).
- Rédiger les descriptions de PR en phrases simples et factuelles, sans formules creuses.

## Sécurité

- Aucun secret, clé d'API ni donnée personnelle réelle dans le code, les fixtures ou le seed. Utiliser des valeurs fictives (`@example.test`).
- Semgrep bloque la CI. Pour un faux positif, un `nosemgrep:` avec la règle et une phrase de justification, jamais un contournement général.
- Les origines CORS viennent de `CORS_ALLOWED_ORIGINS`. Les variables lisibles par le navigateur passent par `$env/dynamic/public` (`PUBLIC_*`), les autres par `$env/dynamic/private`.

## Pièges connus

- Les scripts d'initialisation MySQL de `docker-compose.yml` ne tournent que sur un volume vide.
- Le seed déclare le hash bcrypt de dev une seule fois (`@mot_de_passe_dev`) : ne pas le dupliquer, Semgrep le signalerait.
- `cargo fmt --check` échoue en CI sur du code non formaté : lancer `cargo fmt` avant de commiter.
- CodeRabbit relit les PR mais a une limite de revues gratuites. Son absence de commentaire ne vaut pas validation.
