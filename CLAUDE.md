# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> Le code, les commentaires, la doc et les messages de commit de ce dépôt sont **en français**. Garde
> cette convention. Fins de ligne **LF** partout (`.gitattributes`).

## Commandes

Il n'y a **pas de projet npm à la racine** : `desktop/` et `mobile/` ont chacun le leur
(SvelteKit 3 : **Node ≥ 22.17**, config dans `vite.config.js` — plus de `svelte.config.js` —,
imports internes via l'alias `#lib/…` avec extension, ex. `#lib/ipc.ts`).
Les commandes Cargo se lancent depuis la **racine** (le workspace couvre tout le monorepo).

```bash
# --- Frontend / app (depuis desktop/ ou mobile/) ---
npm install
npm run tauri dev            # desktop : app en dev (front hot-reload, port 1420)
npm run check                # typecheck (svelte-kit sync + svelte-check) — SEUL "lint" du front
npm run build                # front seul → build/
npm run tauri build          # installeurs desktop
# desktop avec le service d'arrière-plan embarqué (compile le daemon en sidecar d'abord) :
node scripts/build-daemon-sidecar.mjs && npm run tauri dev -- --config src-tauri/tauri.service.conf.json

# --- Mobile Android (depuis mobile/, port dev 1430) ---
npx tauri android dev                    # déploie sur émulateur/appareil (ANDROID_HOME + NDK_HOME requis)
npx tauri android build --apk --debug    # APK debug local

# --- Traductions (depuis la racine, après `npm ci` dans desktop/ : le script y prend `typescript`) ---
node scripts/check-i18n.mjs [desktop|mobile]    # mêmes clés et mêmes `{x}` en fr et en (les deux sans argument)

# --- Rust (depuis la racine) ---
cargo test --workspace                          # tout, comme la CI
cargo test -p minestrator-core                  # tests unitaires du core (l'essentiel)
cargo test -p minestrator-core redact::         # un module de tests
cargo test -p minestrator-core nom_du_test      # un test précis
cargo clippy --workspace --all-targets -- -D warnings   # lint (la CI refuse tout avertissement)
# la CI relance clippy avec la feature `ts` : modules `bindings` et derives ts-rs ne sont compilés (donc lintés) que là
cargo clippy --workspace --all-targets --features minestrator-core/ts,minestrator-terminal-mobile/ts -- -D warnings
cargo bindings                                  # régénère les types TS des fronts depuis Rust (ts-rs)
cargo bindings-check                            # échoue si les bindings versionnés ont dérivé (CI)
cargo build -p minestrator-mcp --release        # binaire MCP headless
cargo run -p minestrator-daemon --release       # service d'arrière-plan au premier plan (voir son README)
cargo test -p minestrator-daemon                # tests du service (CLI, unité systemd, plist, SDDL, IPC)
```

Pas de framework de test côté front : la vérification est `npm run check`. Les tests Rust vivent en
modules `#[cfg(test)]` dans `crates/minestrator-core/src/*.rs` et `crates/minestrator-daemon/src/`
(aucun répertoire `tests/`), plus le contrôle des bindings du crate mobile
(`mobile/src-tauri/src/bindings.rs`, feature `ts`).
`cargo bindings` / `cargo bindings-check` sont des alias (`.cargo/config.toml`) qui lancent les tests
`regenerate_bindings` / `bindings_are_*` avec la feature `ts` du core et du crate mobile.

**CI** (`.github/workflows/`) :
- `ci.yml` tourne sur push `main` et sur PR : clippy `-D warnings` et `cargo test --workspace` sur
  Linux, Windows et macOS (le code a des branches par OS : un seul runner ne les compile pas
  toutes) ; sur Linux seulement, `cargo bindings-check` et clippy avec la feature `ts`. Pour desktop
  **et** mobile : `npm run check`, `check-i18n.mjs` et `npm audit --omit=dev --audit-level=high`.
- `release.yml` l'appelle en garde-fou avant tout build.
- `audit.yml` lance cargo audit et npm audit chaque semaine et à chaque changement de lockfile.
- `api-watch.yml` surveille l'API MineStrator chaque jour : contrat des réponses
  (`cargo run -p minestrator-core --example api_contract`, lectures seules, secret
  `MINESTRATOR_API_KEY`) et structure de l'OpenAPI publique comparée à
  `docs/api/openapi-resume.txt` (`scripts/api-watch/openapi_resume.py`). Un écart ouvre une issue
  (`surveillance-api`, `surveillance-api-doc`). Un champ lu avec tolérance (`#[serde(default)]`)
  mais indispensable s'ajoute à `RAW_FIELDS` de l'exemple : c'est ainsi que la disparition du
  mot de passe SFTP aurait été vue.
- Dependabot ouvre des PR groupées.

## Architecture

Monorepo **Cargo workspace** : toute la logique vit dans un cœur UI-agnostique, les apps ne sont que
des couches d'adaptation. `ARCHITECTURE.md` est la référence détaillée. Les décomptes chiffrés
(commandes, outils) y vieillissent vite : recompte dans le code si besoin.

```
crates/minestrator-core/   TOUTE la logique métier (façade `Core` + `CoreEvent`)
crates/minestrator-mcp/    serveur MCP headless (stdio)
crates/minestrator-daemon/ service d'arrière-plan Windows/Linux/macOS : superviseur, IPC, push FCM
desktop/src-tauri/         adaptation desktop : commandes IPC (toutes dans `commands.rs`), tray, events, updater
desktop/src/               SvelteKit + Svelte 5 (runes) + TS
mobile/src-tauri/          adaptation Android/iOS : sous-ensemble des commandes, réparties entre
                           `commands.rs`, `files.rs`, `alerts.rs`, `background.rs`, `update.rs`,
                           `apk_installer.rs`
mobile/src/                UI tactile, même core — front distinct (ipc.ts, types.ts, i18n propres)
```

### Invariants à ne pas casser

1. **Tout le réseau vit en Rust, jamais dans le webview.** HTTP, WebSocket, SFTP, uploads paste.
   Raison dure : le handshake WS Wings exige l'en-tête `Origin: https://minestrator.com`, **impossible
   à forger depuis un navigateur**. C'est la justification n°1 de l'architecture. La clé API n'atteint
   jamais le JS.
2. **`minestrator-core` ne connaît aucune UI.** Rien de Tauri/Svelte n'y entre : le daemon et le MCP
   headless l'utilisent tels quels.
3. **Le front n'appelle jamais `invoke` en direct** — tout passe par la façade typée `src/lib/ipc.ts`.
4. **Envoi via REST, WS en lecture seule.** Commandes et power actions passent par les endpoints REST
   (`PUT /server/{id}/command`, `/poweraction`) ; le WebSocket ne sert qu'à *recevoir* output/stats/status.
5. **Les events console sont taggés par `conn_id`, pas par `server_id`** : plusieurs onglets ou fenêtres
   peuvent observer le même serveur indépendamment.
6. **Shell à onglets keep-alive** (une seule route `/`) : les panneaux inactifs restent montés (masqués
   en `display`) pour préserver WS, scrollback et session SFTP. N'introduis pas de route par serveur.

### Chaînes de fichiers à respecter

**Ajouter une fonctionnalité exposée à l'UI** (desktop) :
`crates/minestrator-core/src/<module>.rs` → méthode publique sur `Core` (`core/src/lib.rs`) →
`desktop/src-tauri/src/commands.rs` (`#[tauri::command]`) → **enregistrement dans le
`generate_handler!` de `desktop/src-tauri/src/lib.rs`** (oubli fréquent) → type IPC éventuel (chaîne
suivante) → `desktop/src/lib/ipc.ts` → clés i18n dans **`i18n/fr.ts` ET `i18n/en.ts`** (mêmes
arborescences de clés des deux côtés ; le type `Dict` est dérivé de `fr.ts`, donc un oubli côté `en`
casse le typecheck).

**Ajouter / modifier un type IPC** (réponse de commande, payload d'event, argument structuré) : les
types TS ne s'écrivent **jamais à la main**, ils sont générés par ts-rs. Sur la struct/enum Rust
sérialisée : `#[cfg_attr(feature = "ts", derive(ts_rs::TS))]` (attributs ts-rs eux aussi sous
`cfg_attr(feature = "ts", ts(...))`) → l'ajouter à `bindings::core()` dans
`crates/minestrator-core/src/bindings.rs` (type propre à l'adaptation mobile :
`mobile/src-tauri/src/bindings.rs`) → **`cargo bindings`** → commiter `desktop/src/lib/bindings/` et
`mobile/src/lib/bindings/` (générés, versionnés). `types.ts` (desktop et mobile) ré-exporte tout via
`export type *` : rien à y ajouter ; il ne garde que les unions purement front (`PowerAction`…).
ts-rs suit les attributs serde ; un `skip_serializing_if` **sans** `default` (champ omis du JSON) exige
`ts(optional)`. `Option<T>` sort en `T | null`, les entiers 64 bits en `number`. `cargo bindings-check`
(CI) échoue si les fichiers versionnés ne correspondent plus au Rust.

**Côté mobile**, la chaîne est parallèle et ne partage aucun fichier front avec le desktop :
`mobile/src-tauri/src/*.rs` → `generate_handler!` de `mobile/src-tauri/src/lib.rs` →
`mobile/src/lib/ipc.ts` + `types.ts` → `mobile/src/lib/i18n.ts` (un seul fichier, dictionnaires
`fr`/`en` **plats et non typés** : `en` commence par `...fr`, une clé oubliée s'afficherait en
français). `node scripts/check-i18n.mjs` (lancé par la CI) exige les mêmes clés et les mêmes
paramètres `{x}` en fr et en, côté mobile comme desktop — même pour un texte identique.

**Ajouter un event poussé au front** : variant de `CoreEvent` (`core/src/events.rs`, payload
exporté par ts-rs comme ci-dessus) → bras dans `forward()` de `desktop/src-tauri/src/lib.rs` **et** de
`mobile/src-tauri/src/lib.rs` (match exhaustif : la compilation le réclame), qui émet un event
Tauri nommé `domaine://nom` → abonnement typé dans `src/lib/events.ts` de chaque front. Un variant
purement interne (ex. `ConsoleLog`, déclencheur du Copilote) n'est pas relayé.

**Mode démo** : si la réponse d'une nouvelle commande contient des données identifiantes (noms de
serveur/MyBox, pseudos, IP, e-mails, références), enveloppe l'appel dans `demo(invoke(...), transform)`
dans `ipc.ts` avec les helpers de `fake.svelte.ts` — sinon le mode « données de démo » (captures
publiables) laisse fuiter les vraies valeurs. La substitution ne touche que l'affichage, jamais ce qui
est envoyé au serveur.

**Ajouter un outil MCP** : `crates/minestrator-core/src/mcp.rs` → schéma dans `tool_list()` +
`dispatch_inner()` + inscription dans `READ_TOOLS` **ou** `WRITE_TOOLS`. La garde est en
**deny-by-default** : un outil absent de `READ_TOOLS` est traité comme modifiant, un outil absent des
deux listes est refusé. Un test du module vérifie cette cohérence. Puis : classement dans un groupe
(`TOOL_GROUPS` de `mcp_catalog.rs`, plus `NON_DESTRUCTIVE_TOOLS` / `IDEMPOTENT_TOOLS` /
`OPEN_WORLD_TOOLS` pour les annotations) et, pour un outil modifiant, une règle d'annulation dans
`agent_guard/undo.rs` (`plan_for`) et éventuellement une portée dans `agent_guard/scope.rs` — des
tests échouent sinon. Un outil long appelle `mcp_ctx::progress` / `cancelled`, et `mcp_ctx::confirm`
**avant** tout effet (l'ère sans état rejoue l'appel). Mets `MCP.md` à jour (catalogue).

**Ajouter un fournisseur LLM** : un variant dans `llm.rs` + son (dé)sérialiseur ; l'agent parle un
format normalisé (`ToolSpec`/`Msg`/`ToolCall`/`ToolResult`), `copilot.rs` ne bouge pas. Les agents CLI
locaux (Claude Code / OpenCode / Gemini CLI) sont isolés dans `cli_agent.rs` (flags, config MCP, parsing).

**Erreurs** : `core/src/error.rs` — l'enum `Error` sérialise en `{ kind, message }` via `ErrorPayload`
(type TS généré `AppError`, discriminant `ErrorKind` → `AppErrorKind`). Ajouter un variant implique de
le rattacher dans `error_kind()` (+ `ErrorKind` et `as_str()` si le discriminant est nouveau),
`cargo bindings`, puis `humanizeError()` (`ipc.ts`) et la clé `errors.<kind>` en fr+en.
Le mobile a son propre `humanizeError()` (`mobile/src/lib/ipc.ts`) qui lit des clés **`error.<kind>`**
(singulier) dans `i18n.ts`, avec repli sur le message brut si la clé manque.

### Points transverses

- **Adaptation par jeu** : `core/src/games.rs` (`GameCapabilities`, dérivé du nom d'egg Pterodactyl) est
  la **source unique** qui pilote les vues exposées, l'autocomplétion et la coloration de la console, la
  marketplace et les outils du Copilote. Un nouveau jeu se déclare là, pas dans les composants.
- **Secrets** : **aucun identifiant ni secret en clair** — tout passe par `core/src/secrets.rs`, qui
  aiguille vers le stockage sécurisé natif : trousseau de l'OS (`keyring`) sur desktop, **Keystore
  Android** (`android-native-keyring-store`, migration automatique de l'ancien `secrets.json`) sur
  Android. Le daemon force le backend fichier (`secrets/file_store.rs`, `MINESTRATOR_SECRETS_FILE`
  + `MINESTRATOR_DATA_DIR`) : dossier machine à accès restreint, contenu **chiffré DPAPI** sous
  Windows. Un nouveau secret = un compte `KEYRING_ACCOUNT_*` dans `config.rs` + ses fonctions dans
  `secrets.rs` ; jamais dans un `PersistedConfig`, `localStorage` ou un journal. Le **mot de passe
  SFTP** vient de `GET /server/{id}/sftp` (chaque lecture s'inscrit dans l'historique d'activité du
  serveur : une par session SFTP, pas par opération ; `GET /server/{id}` ne le donne plus). En
  secours, saisi par serveur (`sftp-password-<id>`), vérifié avant d'être enregistré, effacé avec le compte qui l'a enregistré (`sftp_passwords.json` :
  serveur → id utilisateur, aucun secret).
  **Secrets des agents** (`agent_secrets.rs`) : un agent n'écrit jamais un token ou un mot de passe
  en clair, il écrit `{{secret:NOM}}` (valeur sous `agent-secret-<nom>`, index non secret
  `agent_secrets.json`). Un outil qui écrit du contenu fourni par un agent appelle
  `Core::resolve_secret_refs` **avant tout effet** (refus pour le Copilote, erreur sur un nom
  inconnu) ; toute valeur résolue est ensuite masquée par `redact.rs` dans les sorties
  (`mcp::dispatch`, `Core::redact_ai` même anonymisation désactivée). Ne contourne pas ces deux
  points.
- **Plusieurs comptes** (`core/src/accounts.rs`, app seulement) : la clé du compte **actif** reste
  sous `api-key` — c'est elle que lisent MCP headless, agents CLI, superviseur et activation du
  service, sans rien savoir des autres comptes ; les comptes inactifs sous `api-key-<idUtilisateur>` ;
  la liste non secrète dans `accounts.json`. Tout échange de clés passe par les fonctions de
  `accounts.rs` (copie vérifiée avant écrasement, rétablissement en cas d'échec) : n'écris jamais
  `api-key` directement pour changer de compte. Le service d'arrière-plan reste à **clé unique**
  (`authenticate_and_store` / `logout`) et garde le compte avec lequel il a été activé.
- **Service d'arrière-plan** (`docs/SERVICE.md`) : `core/src/service.rs` porte le protocole IPC, la
  décision « qui supervise » et le lien côté app (superviseur local mis en veille quand le service
  surveille le même compte). Le service ne s'embarque dans les installeurs qu'avec la surcouche
  `tauri build --config src-tauri/tauri.service.conf.json` (utilisée par `release.yml`). Windows :
  l'app s'installe **toujours pour l'utilisateur** (aucun droit admin) ; seul le service en
  demande, à l'activation, et exécute une copie protégée du binaire sous `Program Files`.
- **Confidentialité** : tout ce qui sort vers un LLM, un service de paste ou un export de journaux
  passe par `redact.rs` (mots de passe, IPv4, e-mails, secrets `clé=valeur`). Ne contourne pas ce filtre.
- **Agents CLI du Copilote** (`cli_agent.rs`) : ils lisent du contenu non fiable (chat des joueurs),
  donc leurs outils **natifs** (shell, disque local) sont retirés, avec un mécanisme propre à chaque
  CLI et des tests qui le vérifient. Ne réintroduis jamais `yolo`, ni de `--allowedTools` sans
  `--tools`, ni de serveur MCP entier dans une liste blanche. Ils n'accèdent au MCP officiel que
  par notre serveur `--mcp`, qui applique la politique du Copilote (`official_relay.rs`) : leur
  config ne contient aucune clé. Elle reste un `RunDir` : il doit vivre aussi longtemps que le
  processus de l'agent, et pas plus.
- **Politique du Copilote** (`official_relay.rs`) : deny-by-default. Outils officiels en lecture
  (liste `readonly=1`) ; en écriture, seule la liste blanche `COPILOT_OFFICIAL_WRITES` ; portée
  limitée au serveur de la session (toutes les clés qui désignent un serveur). Un outil local
  modifiant qui touche à l'infrastructure, à plusieurs serveurs ou à une configuration persistante
  va dans `INFRA_TOOLS` (jamais donné au Copilote). Un outil qui lit ou écrit sur le disque de
  l'ordinateur (`local_path`) va dans `LOCAL_DISK_TOOLS`, jamais donné au Copilote non plus, même
  en lecture (`copilot_forbidden`). Idem pour les outils des secrets des agents
  (`AGENT_SECRET_TOOLS`) : le Copilote ne résout jamais `{{secret:NOM}}`.
- **Journaux** : `core::logs::init` (fichier tournant dans `<data>/logs`), initialisé par l'app. Sur
  mobile, l'initialisation se fait dans `setup`, après `MINESTRATOR_DATA_DIR`.
- **Double point d'entrée desktop** : `desktop/src-tauri/src/main.rs` lance la boucle MCP stdio au lieu
  d'ouvrir la GUI si l'argument `--mcp` est présent — même `core::mcp::serve_stdio` que le binaire dédié.
- **Charte graphique** : `DESIGN.md` (tokens CSS, dark-first). Ne pas câbler en dur les couleurs
  renvoyées par `/user` (bannières promo temporaires).

## Release

Bumper la version dans **5 fichiers** (ils doivent rester identiques) : `Cargo.toml` (racine,
`[workspace.package]`), `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`,
`mobile/package.json`, `mobile/src-tauri/tauri.conf.json` — ajouter l'entrée `## vX.Y.Z` dans
**`CHANGELOG.md`** (la CI en extrait la section pour le corps de la release ; sans entrée, notes
vides) — puis `git tag vX.Y.Z && git push origin vX.Y.Z`. Le skill projet `release-changelog`
(`.claude/skills/`) déroule tout le processus et fixe le style des notes (effet visible pour
l'utilisateur, aucun nom de fonction/fichier).
`.github/workflows/release.yml` build les 3 OS (avec la surcouche service), une archive portable
Windows et **un APK signé par architecture** (`_android-arm64.apk`, `_android-armv7.apk`), signe
les artefacts de mise à jour, génère `latest.json` et crée une release **draft** à publier à la
main (l'endpoint updater ne résout que vers une release publiée). Détails : `docs/AUTO-UPDATE.md`.
- **Noms des APK** : les apps ≤ 0.8.0 installent le premier `.apk` de la release, triés par nom ;
  `-arm64` doit donc rester premier dans l'ordre alphabétique. Les versions récentes choisissent
  par suffixe d'ABI (`pick_apk`, `mobile/src-tauri/src/update.rs`, testé). Tout renommage touche
  les deux.
- **Version portable** : un `portable.txt` à côté de l'exécutable (`is_portable()`,
  `desktop/src-tauri/src/commands.rs`) fait ouvrir la page de téléchargement au lieu de lancer un
  installeur de mise à jour ; pas de service d'arrière-plan dans ce mode.

⚠️ `mobile/src-tauri/gen/android` est **versionné** et personnalisé (`AndroidManifest.xml`,
signature dans `build.gradle.kts`, plugins Kotlin `ApkInstallerPlugin`/`BackgroundMonitorPlugin`,
`MonitorService`). **Ne jamais relancer `tauri android init`** : il écraserait ces personnalisations.
Les keystores (`*.jks`, `keystore.properties`) et `updater-private.key` ne doivent jamais être commités.

## Documentation

| Doc | Contenu |
|---|---|
| `ARCHITECTURE.md` | Couches, modules du core, catalogue IPC/events, faits d'API contraignants |
| `MCP.md` | Serveur MCP : catalogue des outils, gating, transport |
| `COPILOT.md` | Copilote IA : fournisseurs, agents CLI, boucle superviseur → diagnostic |
| `DESIGN.md` | Charte graphique / tokens |
| `docs/AUTO-UPDATE.md`, `docs/PUSH.md` | Updater signé ; notifications push mobile (FCM) |
| `docs/SERVICE.md` | Service d'arrière-plan : secrets machine, IPC, notifications, installeurs |
| `docs/api/REFERENCE.md` | API MineStrator complète, **documentée ou non** (relevé du panel web, accès avec une clé API, structures) — générée par `scripts/api-watch/reference.py` |
| `mobile/README.md` | Spécificités Android (gen/android, signature, périmètre livré) |
| `ROADMAP.md` | Livré / à finir / backlog |
| `CHANGELOG.md` | Notes de version (source du corps des releases GitHub) |
