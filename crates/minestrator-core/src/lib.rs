//! `minestrator-core` — logique métier MineStrator, **indépendante de toute UI**.
//!
//! Réutilisable par plusieurs frontends (desktop Tauri, futur daemon Linux, CLI/TUI) :
//! chacun instancie un [`Core`], appelle ses méthodes, et s'abonne à ses [`CoreEvent`]
//! via [`Core::subscribe`].
//!
//! Le token API est géré en interne (trousseau OS) ; les appelants n'ont jamais à le manipuler.

mod accounts;
mod api;
mod archive;
mod automation;
/// Génération des types TypeScript des frontends (feature `ts`, hors build de production).
#[cfg(feature = "ts")]
pub mod bindings;
mod cache;
mod cli;
mod cli_agent;
mod cli_session;
mod config;
mod console;
mod copilot;
mod doctor;
mod error;
mod events;
mod factorio;
mod ficsit;
mod fleet;
mod games;
mod history;
mod llm;
pub mod http;
pub mod logs;
mod mca;
pub mod mcp;
mod models;
mod mods;
pub mod mybox;
mod nbt;
mod official_mcp;
mod official_relay;
pub mod panel_schedules;
mod paste;
mod perf;
mod persist;
mod players;
mod redact;
mod secrets;
mod server_files;
pub mod service;
mod sftp;
mod store;
mod supervisor;
mod thunderstore;
mod umod;
mod updates;
mod uptime;
mod util;
mod webhook;
mod world;
// Contenu, monde et audit : outils MCP check_plugin_deps, world_info (world.rs) et audit_server.
mod findings;
mod jar_meta;
mod plugin_deps;
mod server_audit;
mod yaml_lite;
// Journaux et historique : outils MCP `search_logs`, `error_digest`, `uptime_report`, `list_incidents`.
mod incidents;
mod server_logs;
// Outils des agents MCP : contexte d'appel (progression, confirmation), boucle « agir puis
// vérifier », édition structurée des configs et manifeste, garde des agents.
pub mod mcp_ctx;
// Protocole MCP : transport concurrent, groupes et annotations d'outils, prompts, ressources.
mod mcp_catalog;
mod mcp_prompts;
mod mcp_resources;
mod mcp_transport;
mod agent_loop;
mod config_edit;
mod manifest;
mod agent_guard;
// Monter un serveur de A à Z : prégénération du monde (Chunky), base de données branchée à un
// plugin sans exposer son mot de passe.
mod db_connect;
mod pregen;
// Réseaux proxy (Velocity, BungeeCord) : outils MCP `network_topology` et `link_proxy`, et vue
// Réseau de l'app (`network/view.rs`, méthodes `Core::network_*`).
mod network;
// Depuis l'ordinateur et sur plusieurs serveurs : outils MCP `sync_dir` (dossier local
// synchronisé), `upload_world` (monde envoyé) et `apply_to_servers` (même outil, N serveurs).
mod fleet_apply;
mod local_sync;
mod world_upload;
// Plateforme et version d'un serveur sans le panel : outil MCP `set_server_platform` (catalogue de
// l'hébergeur ou JAR officiel), aussi utilisé par `apply_manifest` (`apply_official`).
mod platform;
// Secrets des agents : valeurs écrites par référence `{{secret:NOM}}`, jamais vues par l'agent.
mod agent_secrets;
// Monter un réseau entier depuis un fichier (« blueprint ») : outils MCP `plan_network`,
// `apply_network`, `export_network` et `network_template`.
mod blueprint;

pub use accounts::{Account, AccountSwitch};
pub use agent_secrets::{AgentSecret, SecretCharset};
pub use agent_guard::{
    ActionOutcome, AgentAction, AgentActionQuery, ChangeOrigin, ChangeStep, Changeset,
    RollbackReport, RollbackStatus, RollbackStep, StepState, WriteScope,
};
pub use archive::ArchiveEntry;
pub use automation::{
    AutomationConfig, AutomationRun, RestartRule, Schedule, ScheduledTask, ServerAutomations,
    TaskAction, TaskInfo,
};
pub use uptime::{Outage, UptimeReport, UptimeSpan, UptimeWindow};
pub use webhook::{WebhookConfig, WebhookDestination, WebhookEvent, WebhookInfo, WebhookKind};
pub use cli_agent::{detect_clis, CliAgent, CliStatus};
pub use copilot::{Autonomy, ChatReply, CopilotConfig, Effort};
pub use error::{Error, ErrorKind, ErrorPayload, Result};
pub use events::{
    Alert, ChatDelta, ConsoleConnection, ConsoleOutput, ConsoleStats, ConsoleStatus,
    CopilotProgress, CopilotStarted, CoreEvent, Diagnosis, ModInstallProgress, ProposedAction,
    SftpProgress,
};
pub use ficsit::{
    FicsitDep, FicsitInstallItem, FicsitInstalledMod, FicsitMod, FicsitModPage, FicsitTarget,
    FicsitVersion, SmlTarget, SmlVersion,
};
pub use games::GameCapabilities;
pub use history::{HistoryPoint, HistorySource, MetricsHistory, PlayersPoint};
pub use panel_schedules::{PanelCron, PanelSchedule, PanelScheduleInput, PanelTask, PanelTaskInput};
pub use players::{
    InventoryItem, ItemEnchantment, KnownPlayer, PlayerDistance, PlayerFilter, PlayerFlags, PlayerInventory,
    PlayerProfile, PlayerSort, PlayerStats, PlayersPage, PlayersQuery,
};
pub use util::data_dir;
/// Base de l'API MineStrator (outillage : contrôle de contrat `examples/api_contract.rs`).
pub use config::API_BASE_URL;
pub use llm::Provider;
pub use mods::{
    FactorioSettings, GameSettings, MarketInstalledMod, MarketMod, MarketModPage, MarketModVersion,
    ModInstallItem,
};
pub use mcp::McpConfig;
pub use mybox::{
    BackupJob, CatalogEgg, CatalogLocation, CreateServerInput, CreatedServer, EggField, FieldValue,
    MyBoxCapacity, MyBoxDisk, MyBoxServerSlot, MyBoxSlots, PauseOutcome, PlacementChoice,
    PlacementPlan, PlacementRequest, ResourceUsage, ServerCatalog, SnapshotJob,
};
pub use nbt::NbtNode;
// Vue Réseau de l'app : réseaux proxy typés (network/view.rs).
pub use network::view::{
    ForwardingMode, LinkEntryChange, LinkEntryName, LinkForcedHost, LinkHostChange, LinkMode,
    LinkPlannedEntry, LinkPlannedHost, LinkPrunedEntry, LinkRequest, LinkSecret, LinkTarget,
    NetworkBackend, NetworkBedrockPort, NetworkCounts, NetworkDatabase, NetworkEntry,
    NetworkFabricProxy, NetworkForcedHost, NetworkGuard, NetworkLinkPlan, NetworkMatch,
    NetworkOutcome, NetworkPaperConfig, NetworkPing, NetworkPingEdition, NetworkPlanStatus,
    NetworkPlatform, NetworkPresetDatabase, NetworkPresetKind, NetworkPresetPlan,
    NetworkPresetRequest, NetworkPresetServer, NetworkProblem, NetworkProxy, NetworkProxyKind,
    NetworkServer, NetworkSeverity, NetworkSnapshot, NetworkStep, NetworkStepCounts,
    NetworkStepStatus, NetworkTarget, NetworkTopology, SecretCheck,
};
pub use redact::PrivacyConfig;
pub use models::{
    ActivityEntry, ActivityPage, Backup, CpuLimits, Egg, InstalledItem, LimitMb, LiveLight, LivePlayers, MarketItem, MarketPage,
    MarketVersion, LiveCpu, LiveNetwork, LiveStats, LiveUptime, LiveUsage, MyBoxDetails, MyBoxInfo,
    MyBoxOffer, MyBoxServer, MyBoxSummary, Players, ServerDetails, ServerListItem, ServerLive,
    ServerProperties, ServersOverview,
    SftpEntry, SftpHostKey,
    Snapshot, Startup, UserNotification, UserProfile,
};
pub use server_files::{
    CompressJob, CompressOutcome, DiskSpace, DiskUsage, DiskUsageItem, ExtractOutcome, MyBoxDiskSpace,
};
pub use service::{ServiceOverview, ServiceStatus};
pub use store::{MetricSample, StoredAlert};
pub use supervisor::{Supervisor, SupervisorConfig, SupervisorHeartbeat, SupervisorState};
pub use updates::{
    ContentKind, ContentUpdate, ContentUpdates, IgnoreReason, IgnoredUpdate, UpdateCheckError,
    UpdateOutcome, UpdateReport, UpdateSelection, UpdateStatus,
};

use api::ApiClient;
use console::ConsoleManager;
use copilot::ChatSession;
use persist::PersistedConfig;
use sftp::SftpManager;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use store::{now_secs, MetricsStore};
use tokio::sync::broadcast;

/// Façade métier : agrège client API, console temps réel, SFTP, historique et events.
pub struct Core {
    api: ApiClient,
    console: Arc<ConsoleManager>,
    sftp: SftpManager,
    store: Arc<MetricsStore>,
    sup_state: Arc<SupervisorState>,
    mcp: PersistedConfig<McpConfig>,
    copilot: PersistedConfig<CopilotConfig>,
    privacy: PersistedConfig<PrivacyConfig>,
    /// Chemin résolu du dossier `Mods/` par serveur Satisfactory (sondé une fois via SFTP, persisté).
    ficsit_paths: PersistedConfig<HashMap<i64, String>>,
    /// Réglages par jeu (non-secrets) : ex. le `username` Factorio. Secrets → trousseau.
    game_settings: PersistedConfig<GameSettings>,
    /// Serveurs dont le mot de passe SFTP est enregistré, avec le compte qui l'a enregistré :
    /// **identifiants seulement**, les mots de passe sont dans le stockage sécurisé. Sert à l'UI et
    /// à les purger avec leur compte (le trousseau ne sait pas lister ses entrées).
    sftp_saved: PersistedConfig<accounts::SftpIndex>,
    /// Comptes MineStrator enregistrés (non secret ; voir [`accounts`]).
    accounts: PersistedConfig<accounts::AccountsFile>,
    /// Sérialise les opérations de compte (connexion, ajout, bascule, retrait).
    account_op: tokio::sync::Mutex<()>,
    /// Une conversation = une cellule verrouillable (Mutex async). Le Mutex sync externe ne protège
    /// QUE l'accès à la map ; le tour, lui, tient le Mutex async de la cellule → warm et send (et
    /// deux envois concurrents) se sérialisent sur la MÊME session au lieu de s'écraser.
    chat_sessions: Mutex<HashMap<String, Arc<tokio::sync::Mutex<ChatSession>>>>,
    /// Transferts en cours qu'on peut interrompre, par identifiant de transfert.
    ///
    /// Un envoi peut rester bloqué sans qu'aucune erreur ne survienne — typiquement un fichier
    /// qu'un fournisseur Android doit d'abord rapatrier depuis le cloud : la lecture attend, et
    /// rien ne part. Sans ce drapeau, l'utilisateur n'a aucun moyen d'en sortir.
    transfer_cancels: Mutex<HashMap<String, Arc<std::sync::atomic::AtomicBool>>>,
    /// Cache TTL des lectures d'API stables/semi-stables (voir [`cache`]). Purgé après toute écriture.
    cache: cache::TtlCache,
    /// Dernière vérification des mises à jour de mods/plugins/datapacks, par serveur (voir [`updates`]).
    updates_cache: updates::UpdatesCache,
    /// Listes des joueurs déjà venus, par serveur, gardées une minute (voir [`players`]).
    players: players::RosterCache,
    /// Statistiques de l'hébergeur déjà lues (historique croisé, voir [`history`]).
    host_stats: history::HostStatsCache,
    /// Token API mémorisé → évite une lecture BLOQUANTE du trousseau OS (DPAPI/Keychain/D-Bus) à
    /// CHAQUE appel async. Invalidé au (re)login / logout.
    token_cache: Mutex<Option<String>>,
    /// Id utilisateur mémorisé (stable par token) → évite un `GET /user` de résolution à chaque
    /// `list_servers` / opération snapshot (2 RTT → 1).
    user_id_cache: Mutex<Option<i64>>,
    events: broadcast::Sender<CoreEvent>,
    /// Lien avec le service d'arrière-plan (côté app) : qui supervise, curseur des alertes.
    service_link: service::ServiceLink,
    /// Automatisations (redémarrage automatique, tâches planifiées) : config et état d'exécution.
    automation: automation::AutomationState,
    /// Destinations d'alertes externes (webhooks) : config non secrète et répartiteur.
    webhooks: webhook::WebhookState,
    /// Secrets des agents : index non secret (`agent_secrets.json`, relu à chaque accès) et
    /// valeurs déjà masquées ; les valeurs sont dans le stockage sécurisé.
    agent_secrets: agent_secrets::AgentSecrets,
}

impl Core {
    pub fn new() -> Self {
        http::ensure_default_provider();
        let (events, _rx) = broadcast::channel(1024);
        let api = ApiClient::new();
        let console = Arc::new(ConsoleManager::new(events.clone()));

        // Un frontend peut imposer le dossier de données via MINESTRATOR_DATA_DIR (mobile : dossier
        // privé de l'app). Sinon, dossier de données standard de l'OS ; repli temporaire (pas de
        // secrets ici : historique et réglages seulement).
        let dir = util::data_dir().unwrap_or_else(|| std::env::temp_dir().join("minestrator"));
        let _ = std::fs::create_dir_all(&dir);
        let store = Arc::new(MetricsStore::open(&dir));

        Self {
            api,
            console,
            sftp: SftpManager::new(&dir),
            store,
            sup_state: Arc::new(SupervisorState::load(&dir)),
            mcp: PersistedConfig::load(&dir, "mcp.json"),
            copilot: PersistedConfig::load(&dir, "copilot.json"),
            privacy: PersistedConfig::load(&dir, "privacy.json"),
            ficsit_paths: PersistedConfig::load(&dir, "ficsit_paths.json"),
            game_settings: PersistedConfig::load(&dir, "game_settings.json"),
            sftp_saved: PersistedConfig::load(&dir, "sftp_passwords.json"),
            accounts: PersistedConfig::load(&dir, "accounts.json"),
            account_op: tokio::sync::Mutex::new(()),
            service_link: service::ServiceLink::new(&dir),
            automation: automation::AutomationState::load(&dir),
            webhooks: webhook::WebhookState::load(&dir),
            agent_secrets: agent_secrets::AgentSecrets::new(&dir),
            chat_sessions: Mutex::new(HashMap::new()),
            transfer_cancels: Mutex::new(HashMap::new()),
            cache: cache::TtlCache::default(),
            updates_cache: updates::UpdatesCache::default(),
            players: players::RosterCache::default(),
            host_stats: history::HostStatsCache::default(),
            token_cache: Mutex::new(None),
            user_id_cache: Mutex::new(None),
            events,
        }
    }

    /// Accès (interne) au cache TTL partagé, utilisé par le dispatch MCP.
    pub(crate) fn cache(&self) -> &cache::TtlCache {
        &self.cache
    }

    /// Construit un superviseur autonome (à démarrer dans un runtime tokio).
    pub fn supervisor(&self) -> Supervisor {
        Supervisor::new(
            self.api.clone(),
            self.console.clone(),
            self.store.clone(),
            self.events.clone(),
            self.sup_state.clone(),
        )
    }

    /// Historique de métriques d'un serveur, depuis `since_secs` secondes.
    pub fn metrics(&self, server_id: i64, since_secs: i64) -> Result<Vec<MetricSample>> {
        self.store.query(server_id, now_secs() - since_secs)
    }

    /// Réglages courants du superviseur.
    pub fn get_supervisor_config(&self) -> SupervisorConfig {
        self.sup_state.config()
    }

    /// Met à jour (et persiste) les réglages du superviseur ; pris en compte à chaud.
    pub fn set_supervisor_config(&self, cfg: SupervisorConfig) {
        self.sup_state.set_config(cfg);
    }

    /// Réglages du serveur MCP.
    pub fn get_mcp_config(&self) -> McpConfig {
        self.mcp.get()
    }

    /// Met à jour (et persiste) les réglages MCP.
    pub fn set_mcp_config(&self, cfg: McpConfig) {
        self.mcp.set(cfg);
    }

    /// Réglages de confidentialité (anonymisation).
    pub fn get_privacy_config(&self) -> PrivacyConfig {
        self.privacy.get()
    }

    /// Met à jour (et persiste) les réglages de confidentialité ; pris en compte à chaud.
    pub fn set_privacy_config(&self, cfg: PrivacyConfig) {
        self.privacy.set(cfg);
    }

    /// Anonymise un texte destiné à un agent IA **si** l'anonymisation IA est activée. Les valeurs
    /// des secrets des agents sont remplacées par leur référence `{{secret:NOM}}` dans tous les
    /// cas (`agent_secrets.rs`).
    pub(crate) fn redact_ai(&self, text: &str) -> String {
        self.refresh_secret_masks();
        if self.privacy.get().redact_ai {
            redact::redact(text)
        } else {
            redact::mask_known_secrets(text).into_owned()
        }
    }

    // --- Copilote (agent LLM multi-fournisseur) ----------------------------

    /// Réglages du Copilote.
    pub fn get_copilot_config(&self) -> CopilotConfig {
        self.copilot.get()
    }

    /// Lecture EMPRUNTANTE de la config Copilote (pas de `clone()` de toute la struct) — pour les
    /// boucles chaudes qui n'extraient que quelques champs. La closure ne doit pas `.await`.
    pub(crate) fn copilot_config_with<R>(&self, f: impl FnOnce(&CopilotConfig) -> R) -> R {
        self.copilot.with(f)
    }

    /// Met à jour (et persiste) les réglages du Copilote ; pris en compte à chaud.
    pub fn set_copilot_config(&self, cfg: CopilotConfig) {
        self.copilot.set(cfg);
    }

    /// Une clé API LLM est-elle enregistrée pour le fournisseur actuellement sélectionné ?
    pub fn has_copilot_key(&self) -> Result<bool> {
        let slug = self.copilot.get().provider.slug();
        Ok(secrets::read_llm_key(slug)?.is_some())
    }

    /// Enregistre la clé API LLM du fournisseur actuellement sélectionné.
    pub fn set_copilot_key(&self, key: &str) -> Result<()> {
        let slug = self.copilot.get().provider.slug();
        secrets::store_llm_key(slug, key.trim())
    }

    /// Supprime la clé API LLM du fournisseur actuellement sélectionné.
    pub fn clear_copilot_key(&self) -> Result<()> {
        let slug = self.copilot.get().provider.slug();
        secrets::delete_llm_key(slug)
    }

    /// Exécute une action proposée par le Copilote (via la couche d'outils MCP). Le `server_id`
    /// vient du contexte du diagnostic (jamais de la supposition du modèle) et les synonymes
    /// d'arguments sont normalisés avant exécution.
    pub async fn copilot_apply(
        &self,
        server_id: i64,
        tool: &str,
        args: serde_json::Value,
    ) -> Result<String> {
        // Infrastructure, actions multi-serveurs, configuration persistante (INFRA_TOOLS), disque de
        // l'ordinateur (LOCAL_DISK_TOOLS) : jamais par le Copilote, qui lit du contenu non fiable
        // (chat des joueurs). MCP local et app seulement.
        if mcp::copilot_forbidden(tool) {
            return Err(Error::Invalid(format!(
                "« {tool} » est réservé à l'app et au serveur MCP local : le Copilote ne l'exécute jamais."
            )));
        }
        // Outil du MCP officiel proposé par le Copilote : même règle qu'en autonome (lecture ou
        // liste blanche, portée limitée au serveur du diagnostic) ; tout autre outil est refusé.
        if !copilot::is_local_tool(tool) {
            return official_relay::copilot_apply(self, server_id, tool, args)
                .await
                .map_err(Error::Invalid);
        }
        let args = copilot::prepare_action_args(server_id, tool, args);
        mcp::dispatch(self, tool, args)
            .await
            .map_err(Error::Unexpected)
    }

    /// Démarre l'écoute des alertes par le Copilote (à appeler dans un runtime tokio).
    pub fn spawn_copilot(self: Arc<Self>) {
        copilot::spawn(self);
    }

    /// Déclenche manuellement un diagnostic (bouton « Diagnostiquer » / test).
    pub fn diagnose_now(self: Arc<Self>, server_id: i64, server_name: String) {
        tokio::spawn(async move {
            copilot::run(
                &self,
                copilot::Incident {
                    server_id,
                    server_name,
                    trigger: "manual".into(),
                    severity: "warning".into(),
                    message: "Diagnostic manuel demandé.".into(),
                    selection: None,
                },
                true,
            )
            .await;
        });
    }

    /// Analyse de performance (Spark) : collecte health/tps/gc + profiler, puis le Copilote
    /// analyse et propose. Déclenchée manuellement (bouton) ou sur surcharge (auto).
    pub fn analyze_performance(self: Arc<Self>, server_id: i64, server_name: String) {
        tokio::spawn(async move {
            copilot::run_performance(&self, server_id, server_name, true).await;
        });
    }

    /// Cellule verrouillable d'une conversation (créée à la volée). Le Mutex sync n'est tenu que le
    /// temps du get-or-create ; l'appelant verrouille ensuite le Mutex async pour toute la durée du tour.
    fn chat_session_cell(&self, session_id: &str) -> Arc<tokio::sync::Mutex<ChatSession>> {
        self.chat_sessions
            .lock()
            .unwrap()
            .entry(session_id.to_string())
            .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(ChatSession::new())))
            .clone()
    }

    /// Envoie un message dans une conversation assistant (onglet Assistant). Multi-tours par
    /// `session_id`. `autonomous` : l'agent peut exécuter les actions ; sinon il les propose.
    pub async fn chat_send(
        &self,
        session_id: String,
        server_id: i64,
        server_name: String,
        message: String,
        autonomous: bool,
    ) -> ChatReply {
        // Verrou (POSSÉDÉ) tenu tout le tour → sérialise contre le pré-chauffage et les envois
        // concurrents ; les mutations (cli_session, process) persistent via l'Arc partagé, sans
        // remove/insert. `lock_owned` = la garde détient l'Arc (pas d'emprunt d'un local).
        let mut session = self.chat_session_cell(&session_id).lock_owned().await;
        copilot::chat_turn(
            self,
            &mut session,
            server_id,
            &server_name,
            &message,
            autonomous,
            &session_id,
        )
        .await
    }

    /// Réinitialise une conversation assistant (retire la cellule → son process persistant est tué
    /// au drop ; un tour en cours la garde vivante jusqu'à sa fin grâce à l'Arc).
    pub fn chat_reset(&self, session_id: &str) {
        self.chat_sessions.lock().unwrap().remove(session_id);
    }

    /// F — pré-chauffe le process agent persistant d'une session **avant** le 1er message
    /// (best-effort). Masque le bootstrap Node + MCP derrière le temps d'ouverture de l'onglet.
    /// `server_id` : le serveur de la conversation, auquel le process est borné dès son lancement.
    pub async fn chat_warm(&self, session_id: String, server_id: i64, autonomous: bool) {
        let cfg = self.get_copilot_config();
        if cfg.provider != Provider::LocalCli || cfg.cli_agent != CliAgent::ClaudeCode {
            return; // pré-chauffe pertinente uniquement pour le process persistant Claude Code
        }
        // best-effort : si un tour est déjà en cours (cellule verrouillée), on NE pré-chauffe pas —
        // surtout, on n'écrase pas la session du tour (c'était la cause de la race warm/send).
        if let Ok(mut session) = self.chat_session_cell(&session_id).try_lock_owned() {
            copilot::chat_warm(&cfg, &mut session, server_id, autonomous).await;
        }
    }

    /// Analyse un extrait de texte sélectionné par l'utilisateur (clic droit → Copilote).
    pub fn copilot_analyze(self: Arc<Self>, server_id: i64, server_name: String, text: String) {
        // La sélection part vers un LLM → anonymise si activé.
        let selection = self.redact_ai(&text);
        tokio::spawn(async move {
            copilot::run(
                &self,
                copilot::Incident {
                    server_id,
                    server_name,
                    trigger: "selection".into(),
                    severity: "warning".into(),
                    message: "Analyse de sélection.".into(),
                    selection: Some(selection),
                },
                true,
            )
            .await;
        });
    }

    /// Nom connu d'un serveur (via le superviseur), sinon `#id`.
    pub(crate) fn server_name(&self, id: i64) -> String {
        self.sup_state.name_of(id)
    }

    /// Limites `(cpu_limit, disk_mb)` connues d'un serveur (via le superviseur).
    pub(crate) fn server_limits(&self, id: i64) -> Option<(i64, i64)> {
        self.sup_state.limits_of(id)
    }

    /// Émet un event métier (usage interne au cœur).
    pub(crate) fn emit(&self, ev: CoreEvent) {
        let _ = self.events.send(ev);
    }

    /// S'abonner au flux d'events métier (console, superviseur, copilote…).
    pub fn subscribe(&self) -> broadcast::Receiver<CoreEvent> {
        self.events.subscribe()
    }

    fn token(&self) -> Result<String> {
        if let Some(t) = self.token_cache.lock().unwrap().clone() {
            return Ok(t);
        }
        let t = secrets::read_key()?.ok_or(Error::NoKey)?;
        *self.token_cache.lock().unwrap() = Some(t.clone());
        Ok(t)
    }

    /// Id utilisateur courant, mémorisé (stable par token). Évite le `GET /user` de résolution que
    /// répétaient `list_servers` et les opérations snapshot.
    async fn user_id(&self) -> Result<i64> {
        if let Some(id) = *self.user_id_cache.lock().unwrap() {
            return Ok(id);
        }
        let id = self.api.get_user(&self.token()?).await?.id;
        *self.user_id_cache.lock().unwrap() = Some(id);
        Ok(id)
    }

    // --- Authentification --------------------------------------------------
    //
    // `authenticate_and_store` et `logout` gèrent une **clé unique** : c'est le modèle du service
    // d'arrière-plan, qui ne garde jamais que la clé du compte qu'il surveille. L'app passe par les
    // opérations de compte de `accounts.rs` (`sign_in`, `add_account`, `switch_account`,
    // `remove_account`, `sign_out`, `session_user`).

    /// Valide une clé et la range comme clé active, en remplaçant la précédente (service
    /// d'arrière-plan ; l'app utilise [`Core::sign_in`]).
    pub async fn authenticate_and_store(&self, key: &str) -> Result<UserProfile> {
        let (profile, token) = self.api.authenticate(key).await?;
        secrets::store_key(&token)?;
        *self.token_cache.lock().unwrap() = Some(token);
        *self.user_id_cache.lock().unwrap() = Some(profile.id);
        tracing::info!(user = %profile.pseudo, "clé API validée et enregistrée");
        Ok(profile)
    }

    pub fn has_key(&self) -> Result<bool> {
        if self.token_cache.lock().unwrap().is_some() {
            return Ok(true);
        }
        Ok(secrets::read_key()?.is_some())
    }

    /// Efface la clé active et tous les mots de passe SFTP enregistrés (service d'arrière-plan ;
    /// l'app utilise [`Core::sign_out`], qui ne retire que le compte actif).
    pub fn logout(&self) -> Result<()> {
        *self.token_cache.lock().unwrap() = None;
        *self.user_id_cache.lock().unwrap() = None;
        self.purge_sftp_passwords();
        secrets::delete_key()
    }

    pub async fn get_user(&self) -> Result<UserProfile> {
        self.api.get_user(&self.token()?).await
    }

    // --- Serveurs ----------------------------------------------------------

    pub async fn list_servers(&self) -> Result<ServersOverview> {
        let token = self.token()?;
        let user_id = self.user_id().await?;
        self.api.list_servers(&token, user_id).await
    }

    /// Famille de jeu d'un serveur (`minecraft` | `satisfactory` | `generic`), pour adapter l'IA
    /// (prompts + outils) au jeu. Repli `generic` si indisponible. Lookup léger (un GET).
    pub(crate) async fn server_family(&self, id: i64) -> String {
        self.list_servers()
            .await
            .ok()
            .and_then(|o| o.servers.into_iter().find(|s| s.id == id))
            .map(|s| s.capabilities.family)
            .unwrap_or_else(|| "generic".to_string())
    }

    pub async fn server_details(&self, id: i64) -> Result<ServerDetails> {
        self.api.get_server(&self.token()?, id).await
    }

    pub async fn live_light(&self, id: i64) -> Result<LiveLight> {
        self.api.get_live_light(&self.token()?, id).await
    }

    /// État temps réel complet (consommation instantanée dont FlexCore, réseau, uptime) en un
    /// GET — là où il fallait auparavant ouvrir un WebSocket éphémère et attendre un échantillon.
    pub async fn server_live(&self, id: i64) -> Result<ServerLive> {
        self.api.get_server_live(&self.token()?, id).await
    }

    /// Réglages du serveur (`server.properties`), sans SFTP.
    pub async fn server_properties(&self, id: i64) -> Result<ServerProperties> {
        self.api.get_properties(&self.token()?, id).await
    }

    // --- Tâches planifiées du panel MineStrator (exécutées par l'hébergeur) --------

    /// Tâches planifiées du panel d'un serveur, actions triées dans l'ordre d'exécution.
    pub async fn panel_schedules(&self, id: i64) -> Result<Vec<PanelSchedule>> {
        self.api.panel_schedules(&self.token()?, id).await
    }

    /// Crée une tâche planifiée (saisie vérifiée avant envoi).
    pub async fn create_panel_schedule(&self, id: i64, input: PanelScheduleInput) -> Result<()> {
        let input = input.validated()?;
        self.api.create_panel_schedule(&self.token()?, id, &input).await
    }

    /// Modifie une tâche planifiée (nom, planification, activation).
    pub async fn update_panel_schedule(&self, id: i64, schedule_id: i64, input: PanelScheduleInput) -> Result<()> {
        let input = input.validated()?;
        self.api.update_panel_schedule(&self.token()?, id, schedule_id, &input).await
    }

    pub async fn delete_panel_schedule(&self, id: i64, schedule_id: i64) -> Result<()> {
        self.api.delete_panel_schedule(&self.token()?, id, schedule_id).await
    }

    /// Ajoute une action à la fin d'une tâche planifiée.
    pub async fn add_panel_task(&self, id: i64, schedule_id: i64, input: PanelTaskInput) -> Result<()> {
        let input = input.validated()?;
        self.api.add_panel_task(&self.token()?, id, schedule_id, &input).await
    }

    pub async fn update_panel_task(&self, id: i64, schedule_id: i64, task_id: i64, input: PanelTaskInput) -> Result<()> {
        let input = input.validated()?;
        self.api.update_panel_task(&self.token()?, id, schedule_id, task_id, &input).await
    }

    pub async fn delete_panel_task(&self, id: i64, schedule_id: i64, task_id: i64) -> Result<()> {
        self.api.delete_panel_task(&self.token()?, id, schedule_id, task_id).await
    }

    /// Réordonne les actions d'une tâche planifiée (`task_ids` dans le nouvel ordre).
    pub async fn reorder_panel_tasks(&self, id: i64, schedule_id: i64, task_ids: Vec<i64>) -> Result<()> {
        if task_ids.is_empty() {
            return Ok(());
        }
        self.api.reorder_panel_tasks(&self.token()?, id, schedule_id, &task_ids).await
    }

    /// Modifie **un** réglage existant ; effet au prochain démarrage.
    pub async fn set_server_property(&self, id: i64, property: &str, value: &str) -> Result<()> {
        let property = property.trim();
        if property.is_empty() {
            return Err(Error::Unexpected("nom de réglage vide".into()));
        }
        self.api.set_property(&self.token()?, id, property, value).await
    }

    /// Détail d'une MyBox : renouvellement automatique, ressources restantes, offre, serveurs.
    pub async fn mybox_details(&self, id: i64) -> Result<MyBoxDetails> {
        self.api.get_mybox(&self.token()?, id).await
    }

    /// Joueurs en ligne de plusieurs serveurs en **un seul appel** — pour une liste, là où
    /// interroger [`Self::live_light`] serveur par serveur coûterait N requêtes. Ne renvoie que
    /// les joueurs : le CPU/RAM/disque et le statut restent du ressort de `live_light`.
    pub async fn live_players_bulk(&self, ids: &[i64]) -> Result<Vec<LivePlayers>> {
        self.api.live_players_bulk(&self.token()?, ids).await
    }

    /// Journal d'audit d'un serveur. `limit` est borné : l'API en garde des milliers d'entrées
    /// (2 173 sur un serveur de test) et une vue n'en affiche qu'une poignée.
    pub async fn server_activity(&self, id: i64, limit: i64, offset: i64) -> Result<ActivityPage> {
        let limit = limit.clamp(1, 100);
        let offset = offset.max(0);
        self.api.server_activity(&self.token()?, id, limit, offset).await
    }

    /// Notifications de l'hébergeur (lecture seule : aucun endpoint de marquage « lu » n'est
    /// accessible avec une clé du panel). Cache court — elles bougent peu et la vue peut être
    /// rouverte souvent.
    pub async fn user_notifications(&self) -> Result<Vec<UserNotification>> {
        const KEY: &str = "user:notifications";
        if let Some(hit) = self.cache.get(KEY) {
            if let Ok(list) = serde_json::from_str(&hit) {
                return Ok(list);
            }
        }
        let list = self.api.get_notifications(&self.token()?).await?;
        if let Ok(json) = serde_json::to_string(&list) {
            self.cache.put(KEY.into(), json, std::time::Duration::from_secs(60));
        }
        Ok(list)
    }

    /// Catalogue des eggs de l'hébergeur (jeux + bases de données). Mis en cache une heure : il
    /// ne bouge qu'au rythme des ajouts de jeux côté hébergeur.
    pub async fn list_eggs(&self) -> Result<Vec<Egg>> {
        const KEY: &str = "site:eggs";
        if let Some(hit) = self.cache.get(KEY) {
            if let Ok(eggs) = serde_json::from_str(&hit) {
                return Ok(eggs);
            }
        }
        let eggs = self.api.list_eggs(&self.token()?).await?;
        if let Ok(json) = serde_json::to_string(&eggs) {
            self.cache.put(KEY.into(), json, std::time::Duration::from_secs(3600));
        }
        Ok(eggs)
    }

    pub async fn console_logs(&self, id: i64) -> Result<Vec<String>> {
        self.api.get_console_logs(&self.token()?, id).await
    }

    pub async fn power_action(&self, id: i64, action: &str) -> Result<()> {
        // Marque un arrêt/redémarrage volontaire pour ne pas le confondre avec un crash.
        if matches!(action, "stop" | "stop10" | "kill" | "restart" | "restart10") {
            self.sup_state.mark_expected_stop(id);
        }
        self.api.power_action(&self.token()?, id, action).await
    }

    pub async fn send_command(&self, id: i64, command: &str) -> Result<()> {
        self.api.send_command(&self.token()?, id, command).await
    }

    pub async fn player_action(&self, id: i64, action: &str, player: &str) -> Result<()> {
        let out = self.api.player_action(&self.token()?, id, action, player).await;
        // Drapeaux op/whitelist/ban changés : la liste des joueurs en cache est périmée.
        self.players.invalidate(id);
        out
    }

    // --- Joueurs déjà venus (Minecraft Java, `playerdata/` lu par l'hébergeur) -------------

    /// Joueurs déjà venus sur le serveur, avec recherche, filtre, tri, pagination et statistiques
    /// (voir [`players`]). La liste complète est relue au plus une fois par minute, sauf
    /// `refresh`.
    pub async fn known_players(&self, id: i64, query: PlayersQuery, refresh: bool) -> Result<PlayersPage> {
        let roster = self.player_roster(id, refresh).await?;
        Ok(players::query_roster(&roster, &query, now_secs()))
    }

    /// Liste complète des joueurs déjà venus (cache d'une minute, sauf `refresh`).
    pub(crate) async fn player_roster(&self, id: i64, refresh: bool) -> Result<Arc<players::Roster>> {
        if !refresh {
            if let Some(roster) = self.players.get(id) {
                return Ok(roster);
            }
        }
        let token = self.token()?;
        let api = &self.api;
        let roster = players::fetch_roster(|offset| {
            let token = token.clone();
            async move { api.players_offline(&token, id, players::API_PAGE_MAX, offset).await }
        })
        .await?;
        let roster = Arc::new(roster);
        self.players.put(id, roster.clone());
        Ok(roster)
    }

    /// Fiche d'un joueur : temps de jeu, sessions, dates de venue, état, combats, distances.
    pub async fn player_profile(&self, id: i64, uuid: &str) -> Result<PlayerProfile> {
        let uuid = players::validate_uuid(uuid)?;
        let data = self.api.player_profile(&self.token()?, id, &uuid).await?;
        Ok(players::parse_profile(&data, &uuid))
    }

    /// Inventaire d'un joueur (lecture seule), tel qu'enregistré à sa dernière sauvegarde.
    pub async fn player_inventory(&self, id: i64, uuid: &str) -> Result<PlayerInventory> {
        let uuid = players::validate_uuid(uuid)?;
        let data = self.api.player_inventory(&self.token()?, id, &uuid).await?;
        Ok(players::parse_inventory(&data))
    }

    /// Configuration de démarrage (commande Java + contexte).
    pub async fn get_startup(&self, id: i64) -> Result<Startup> {
        self.api.get_startup(&self.token()?, id).await
    }

    /// Modifie la commande de démarrage (flags JVM). Effet au prochain démarrage.
    pub async fn set_startup_params(&self, id: i64, parameters: &str) -> Result<()> {
        self.api.set_startup_params(&self.token()?, id, parameters).await
    }

    // --- Marketplace (mods & plugins) --------------------------------------

    /// Versions Minecraft connues du catalogue.
    pub async fn market_minecraft_versions(&self) -> Result<Vec<String>> {
        self.api.market_minecraft_versions(&self.token()?).await
    }

    /// Catalogue paginé de mods/plugins (voir `ApiClient::market_list`).
    pub async fn market_list(
        &self,
        kind: &str,
        source: &str,
        page: i64,
        query: &str,
        loader: &str,
        game_version: &str,
    ) -> Result<MarketPage> {
        self.api
            .market_list(&self.token()?, kind, source, page, query, loader, game_version)
            .await
    }

    /// Versions disponibles d'un projet.
    pub async fn market_versions(
        &self,
        source: &str,
        slug_or_id: &str,
        loader: &str,
        game_version: &str,
    ) -> Result<Vec<MarketVersion>> {
        self.api
            .market_versions(&self.token()?, source, slug_or_id, loader, game_version)
            .await
    }

    /// Installe un projet sur un serveur. Seule la source `modrinth` est vérifiée pour
    /// l'installation ; les autres renvoient une erreur explicite (corps à confirmer).
    pub async fn install_mod(
        &self,
        server_id: i64,
        source: &str,
        kind: &str,
        slug: &str,
        version_id: &str,
        loader: &str,
    ) -> Result<()> {
        // Le contenu du serveur change : sa dernière vérification des mises à jour ne vaut plus.
        self.updates_cache.forget(server_id);
        match source {
            "modrinth" => {
                // `kind`/`loader` non requis par l'API Modrinth (placement déterminé côté serveur).
                let _ = (kind, loader);
                self.api
                    .install_modrinth(&self.token()?, server_id, slug, version_id)
                    .await
            }
            "spigot" => {
                // SpigotMC : identifiants numériques. `slug` porte l'id du plugin.
                let plugin_id = slug
                    .parse::<i64>()
                    .map_err(|_| Error::Unexpected("id plugin SpigotMC invalide".into()))?;
                let vid = version_id
                    .parse::<i64>()
                    .map_err(|_| Error::Unexpected("id version SpigotMC invalide".into()))?;
                self.api.install_spigot(&self.token()?, server_id, plugin_id, vid).await
            }
            other => Err(Error::Unexpected(format!(
                "Installation non encore prise en charge pour la source « {other} » (corps de requête à confirmer)."
            ))),
        }
    }

    /// Mods installés sur un serveur.
    pub async fn installed_mods(&self, id: i64) -> Result<Vec<InstalledItem>> {
        self.api.installed_mods(&self.token()?, id).await
    }

    /// Plugins installés sur un serveur.
    pub async fn installed_plugins(&self, id: i64) -> Result<Vec<InstalledItem>> {
        self.api.installed_plugins(&self.token()?, id).await
    }

    /// Datapacks installés dans le monde actif d'un serveur (`GET /server/{id}/datapacks`).
    /// `filename` porte le nom exact (clé des mises à jour), `name` le nom sans extension.
    pub async fn installed_datapacks(&self, id: i64) -> Result<Vec<InstalledItem>> {
        let list = self.api.content_list(&self.token()?, id, ContentKind::Datapacks).await?;
        Ok(updates::datapacks_as_installed(&list))
    }

    // --- Mises à jour des mods, plugins et datapacks (voir `updates.rs`) ---

    /// Mises à jour disponibles des mods, plugins et datapacks d'un serveur Minecraft, d'après la
    /// comparaison de l'hébergeur passée au garde-fou local (variantes d'une autre plateforme et
    /// versions non plus récentes écartées). Sans effet sur le serveur. Le résultat est gardé
    /// 15 minutes ; `force` refait la vérification.
    pub async fn content_updates(&self, server_id: i64, force: bool) -> Result<ContentUpdates> {
        if !force {
            if let Some(cached) = self.updates_cache.get(server_id) {
                return Ok(cached);
            }
        }
        let check = updates::check(&self.api, &self.token()?, server_id, &ContentKind::ALL).await?;
        self.updates_cache.put(server_id, check.public.clone());
        Ok(check.public)
    }

    /// Applique des mises à jour : nouvelle vérification des types concernés, puis, pour chaque
    /// élément retenu, installation de la nouvelle version et suppression de l'ancien fichier. Effet
    /// au prochain démarrage du serveur (`restart_needed`).
    pub async fn apply_content_updates(
        &self,
        server_id: i64,
        items: Vec<UpdateSelection>,
    ) -> Result<UpdateReport> {
        let report = updates::apply(&self.api, &self.token()?, server_id, &items).await;
        self.updates_cache.forget(server_id);
        report
    }

    /// Applique toutes les mises à jour retenues des types demandés (tous si vide), sauf celles des
    /// éléments désactivés sur le serveur (la nouvelle version serait installée active).
    pub async fn apply_all_content_updates(
        &self,
        server_id: i64,
        kinds: &[ContentKind],
    ) -> Result<UpdateReport> {
        let current = self.content_updates(server_id, true).await?;
        let items: Vec<UpdateSelection> = current
            .updates
            .iter()
            .filter(|u| u.enabled && (kinds.is_empty() || kinds.contains(&u.kind)))
            .map(|u| UpdateSelection { kind: u.kind, key: u.key.clone() })
            .collect();
        if items.is_empty() {
            return Ok(UpdateReport { outcomes: Vec::new(), restart_needed: false });
        }
        self.apply_content_updates(server_id, items).await
    }

    // --- Mods Satisfactory (ficsit.app / SMR) ------------------------------
    // Catalogue = API externe publique (pas de token MineStrator). L'installation télécharge les
    // artefacts `LinuxServer` et les écrit dans le dossier `Mods/` du serveur via NOTRE SFTP.

    /// Recherche / tri paginé du catalogue ficsit.app.
    pub async fn ficsit_search(
        &self,
        search: &str,
        offset: i64,
        limit: i64,
        order_by: &str,
        order: &str,
    ) -> Result<FicsitModPage> {
        ficsit::search_mods(search, offset, limit, order_by, order).await
    }

    /// Versions d'un mod ficsit (identifié par son id), récentes d'abord.
    pub async fn ficsit_mod_versions(&self, mod_id: &str) -> Result<Vec<FicsitVersion>> {
        ficsit::mod_versions(mod_id).await
    }

    /// Versions disponibles du Satisfactory Mod Loader (SML).
    pub async fn ficsit_sml_versions(&self) -> Result<Vec<SmlVersion>> {
        ficsit::sml_versions().await
    }

    // --- Marketplaces de mods multi-sources (Thunderstore/Factorio/uMod) — read-path ------
    // Catalogues = API externes publiques ; `source` vient des capacités du serveur (côté front).

    /// Recherche / tri dans le catalogue d'une source de mods.
    pub async fn mods_search(
        &self,
        source: &str,
        family: &str,
        query: &str,
        order: &str,
        page: i64,
    ) -> Result<MarketModPage> {
        mods::search(source, family, query, order, page).await
    }

    /// Versions d'un mod d'une source (référence source-spécifique).
    pub async fn mods_versions(
        &self,
        source: &str,
        reference: &str,
    ) -> Result<Vec<MarketModVersion>> {
        mods::mod_versions(source, reference).await
    }

    // --- Marketplaces génériques : install / gestion (aiguillage par source) ---

    /// Installe un lot de mods d'une source « push SFTP » (tâche de fond). `items` = (référence,
    /// version ; version vide = dernière). Progression via `CoreEvent::ModInstallProgress` (`tid`).
    pub async fn run_mods_install(
        &self,
        server_id: i64,
        source: String,
        items: Vec<(String, String)>,
        tid: String,
    ) {
        let res = match source.as_str() {
            "factorio" => self.factorio_install_inner(server_id, &items, &tid).await,
            other => Err(Error::Unexpected(format!(
                "installation pas encore disponible pour la source « {other} »."
            ))),
        };
        if let Err(e) = res {
            let _ = self.events.send(CoreEvent::ModInstallProgress(ModInstallProgress {
                id: tid,
                phase: "error".into(),
                mod_name: install_label(&items),
                done: 0,
                total: 0,
                status: "error".into(),
                error: Some(e.to_string()),
            }));
        }
    }

    /// Mods installés d'une source, avec leur état activé.
    pub async fn mods_installed(&self, source: &str, server_id: i64) -> Result<Vec<MarketInstalledMod>> {
        match source {
            "factorio" => {
                let conn = self.sftp.ensure(&self.api, &self.token()?, server_id).await?;
                let list = self.factorio_read_mod_list(&conn, server_id).await?;
                Ok(factorio::mod_list_entries(&list)
                    .into_iter()
                    .map(|(name, enabled)| MarketInstalledMod {
                        reference: name.clone(),
                        name,
                        enabled,
                    })
                    .collect())
            }
            other => Err(Error::Unexpected(format!(
                "gestion des mods indisponible pour « {other} »."
            ))),
        }
    }

    /// Active/désactive un mod installé (effet au prochain redémarrage du serveur).
    pub async fn mods_set_enabled(
        &self,
        source: &str,
        server_id: i64,
        reference: &str,
        enabled: bool,
    ) -> Result<()> {
        match source {
            "factorio" => {
                let conn = self.sftp.ensure(&self.api, &self.token()?, server_id).await?;
                let list = self.factorio_read_mod_list(&conn, server_id).await?;
                let updated = factorio::mod_list_set_enabled(&list, reference, enabled);
                let path = format!("{FACTORIO_MODS_DIR}/mod-list.json");
                self.drop_on_err(server_id, sftp::write_bytes(&conn, &path, updated.as_bytes()).await)
            }
            other => Err(Error::Unexpected(format!(
                "gestion des mods indisponible pour « {other} »."
            ))),
        }
    }

    /// Supprime un mod installé : retire son entrée de `mod-list.json` + efface son/ses zip(s).
    pub async fn mods_remove(&self, source: &str, server_id: i64, reference: &str) -> Result<()> {
        match source {
            "factorio" => {
                let conn = self.sftp.ensure(&self.api, &self.token()?, server_id).await?;
                // 1. Efface le(s) zip(s) `{reference}_{version}.zip`.
                if let Ok(entries) = sftp::list(&conn, FACTORIO_MODS_DIR).await {
                    let prefix = format!("{reference}_");
                    for e in entries {
                        if !e.is_dir && e.name.starts_with(&prefix) && e.name.ends_with(".zip") {
                            let _ = sftp::remove(&conn, &e.path, false).await;
                        }
                    }
                }
                // 2. Retire l'entrée de la liste blanche.
                let list = self.factorio_read_mod_list(&conn, server_id).await?;
                let updated = factorio::mod_list_remove(&list, reference);
                let path = format!("{FACTORIO_MODS_DIR}/mod-list.json");
                self.drop_on_err(server_id, sftp::write_bytes(&conn, &path, updated.as_bytes()).await)
            }
            other => Err(Error::Unexpected(format!(
                "gestion des mods indisponible pour « {other} »."
            ))),
        }
    }

    /// Lit `mods/mod-list.json` (vide si absent — Factorio le régénère au démarrage).
    async fn factorio_read_mod_list(&self, conn: &sftp::SftpConn, server_id: i64) -> Result<String> {
        let path = format!("{FACTORIO_MODS_DIR}/mod-list.json");
        match sftp::read_bytes(conn, &path, 4 * 1024 * 1024).await {
            Ok(b) => Ok(String::from_utf8(b).unwrap_or_default()),
            Err(_) => {
                let _ = server_id;
                Ok(String::new())
            }
        }
    }

    /// Installe un lot de mods Factorio : résout (mod + dépendances requises), télécharge (auth
    /// factorio.com + sha1), dépose les zip dans `mods/`, met à jour `mod-list.json`, **redémarre**.
    /// Factorio ne verrouille pas les zip (chargés au démarrage) → pas d'arrêt préalable.
    pub(crate) async fn factorio_install_inner(
        &self,
        server_id: i64,
        items: &[(String, String)],
        tid: &str,
    ) -> Result<()> {
        let label = install_label(items);
        self.mod_progress(tid, &label, "resolving", 0, 0, "active");

        // Identifiants factorio.com (username en clair, token au trousseau).
        let username = self.game_settings.with(|g| g.factorio.username.trim().to_string());
        let token = secrets::read_game_secret("factorio")?.unwrap_or_default();
        if username.is_empty() || token.trim().is_empty() {
            return Err(Error::Unexpected(
                "Configure ton compte factorio.com (username + token) dans Paramètres → Jeux.".into(),
            ));
        }

        // Résolution : mod + dépendances requises, DÉDOUBLONNÉES (une lib partagée = 1 seul zip).
        let mut by_ref: HashMap<String, factorio::FactorioArtifact> = HashMap::new();
        for (reference, version) in items {
            for a in factorio::resolve_install(reference, version).await? {
                by_ref.entry(a.reference.clone()).or_insert(a);
            }
        }
        let artifacts: Vec<factorio::FactorioArtifact> = by_ref.into_values().collect();
        let total = artifacts.len() as u64;

        // 1. Téléchargement (auth + vérification sha1).
        let mut blobs: Vec<(String, String, Vec<u8>)> = Vec::with_capacity(artifacts.len());
        for (i, a) in artifacts.iter().enumerate() {
            self.mod_progress(tid, &label, "downloading", i as u64, total, "active");
            let bytes = factorio::download(a, &username, &token).await?;
            blobs.push((a.reference.clone(), a.file_name.clone(), bytes));
        }

        // 2. Dépôt des zip dans `/mods` (racine SFTP, confirmé).
        let conn = self.sftp.ensure(&self.api, &self.token()?, server_id).await?;
        sftp::ensure_dir(&conn, FACTORIO_MODS_DIR).await;
        for (i, (_r, file_name, bytes)) in blobs.iter().enumerate() {
            self.mod_progress(tid, &label, "uploading", i as u64, total, "active");
            let safe = file_name.rsplit(['/', '\\']).next().unwrap_or(file_name);
            let path = format!("{FACTORIO_MODS_DIR}/{safe}");
            self.drop_on_err(server_id, sftp::write_bytes(&conn, &path, bytes).await)?;
        }

        // 3. Liste blanche d'activation : ajoute les mods installés (conserve le reste).
        let existing = self.factorio_read_mod_list(&conn, server_id).await?;
        let names: Vec<String> = blobs.iter().map(|(r, _, _)| r.clone()).collect();
        let updated = factorio::mod_list_add(
            (!existing.is_empty()).then_some(existing.as_str()),
            &names,
        );
        let list_path = format!("{FACTORIO_MODS_DIR}/mod-list.json");
        self.drop_on_err(server_id, sftp::write_bytes(&conn, &list_path, updated.as_bytes()).await)?;

        // 4. Redémarrage (applique les mods) + fin.
        self.mod_progress(tid, &label, "restarting", total, total, "active");
        let _ = self.power_action(server_id, "restart").await;
        self.mod_progress(tid, &label, "done", total, total, "done");
        Ok(())
    }

    // --- Réglages par jeu (Paramètres → Jeux) ------------------------------

    /// Réglages par jeu (non-secrets).
    pub fn get_game_settings(&self) -> GameSettings {
        self.game_settings.get()
    }
    pub fn set_game_settings(&self, cfg: GameSettings) {
        self.game_settings.set(cfg);
    }

    /// Enregistre le token de download factorio.com (trousseau OS).
    pub fn set_factorio_token(&self, token: &str) -> Result<()> {
        secrets::store_game_secret("factorio", token)
    }
    /// Un token Factorio est-il enregistré ?
    pub fn has_factorio_token(&self) -> Result<bool> {
        Ok(secrets::read_game_secret("factorio")?
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false))
    }
    pub fn clear_factorio_token(&self) -> Result<()> {
        secrets::delete_game_secret("factorio")
    }

    /// Résout (et mémorise) le dossier `Mods/` d'un serveur en sondant le SFTP.
    async fn ficsit_mods_dir(&self, server_id: i64) -> Result<String> {
        if let Some(p) = self.ficsit_paths.with(|m| m.get(&server_id).cloned()) {
            return Ok(p);
        }
        let conn = self.sftp.ensure(&self.api, &self.token()?, server_id).await?;
        // Candidats connus (MineStrator = `/SatisfactoryDedicatedServer/...`).
        for factory in ["/SatisfactoryDedicatedServer/FactoryGame", "/FactoryGame"] {
            if let Ok((true, _)) = sftp::stat(&conn, factory).await {
                let mods = format!("{factory}/Mods");
                sftp::ensure_dir(&conn, &mods).await;
                let mut m = self.ficsit_paths.get();
                m.insert(server_id, mods.clone());
                self.ficsit_paths.set(m);
                return Ok(mods);
            }
        }
        Err(Error::Unexpected(
            "Dossier des mods introuvable (FactoryGame). Est-ce bien un serveur Satisfactory ?".into(),
        ))
    }

    /// Mods installés (dossiers de `Mods/`, hors SML), avec état activé/désactivé.
    pub async fn ficsit_installed(&self, server_id: i64) -> Result<Vec<FicsitInstalledMod>> {
        let mods_dir = self.ficsit_mods_dir(server_id).await?;
        // `&str` plutôt que la `String` : la closure doit être rejouable, donc ne peut pas
        // consommer ses captures — une référence, elle, se recopie à chaque appel.
        let dir = mods_dir.as_str();
        let entries = self
            .with_sftp(server_id, |conn| async move { sftp::list(&conn, dir).await })
            .await?;
        let mut out = Vec::new();
        for e in entries {
            if !e.is_dir {
                continue;
            }
            let (reference, enabled) = match e.name.strip_suffix(".disabled") {
                Some(base) => (base.to_string(), false),
                None => (e.name.clone(), true),
            };
            if reference.eq_ignore_ascii_case("SML") {
                continue; // le loader, pas un mod utilisateur
            }
            out.push(FicsitInstalledMod { name: reference.clone(), reference, enabled });
        }
        out.sort_by_key(|m| m.name.to_lowercase());
        Ok(out)
    }

    /// Active/désactive un mod (renomme son dossier `<ref>` ↔ `<ref>.disabled`).
    pub async fn ficsit_set_enabled(
        &self,
        server_id: i64,
        reference: &str,
        enabled: bool,
    ) -> Result<()> {
        let base = self.ficsit_mods_dir(server_id).await?;
        let base = base.trim_end_matches('/');
        let (from, to) = if enabled {
            (format!("{base}/{reference}.disabled"), format!("{base}/{reference}"))
        } else {
            (format!("{base}/{reference}"), format!("{base}/{reference}.disabled"))
        };
        let (from, to) = (from.as_str(), to.as_str());
        self.with_sftp(server_id, |conn| async move { sftp::rename(&conn, from, to).await })
            .await
    }

    /// Supprime définitivement un mod (dossier activé OU désactivé).
    pub async fn ficsit_remove(&self, server_id: i64, reference: &str) -> Result<()> {
        let base = self.ficsit_mods_dir(server_id).await?;
        let base = base.trim_end_matches('/');
        let conn = self.sftp.ensure(&self.api, &self.token()?, server_id).await?;
        for name in [reference.to_string(), format!("{reference}.disabled")] {
            let p = format!("{base}/{name}");
            if let Ok((true, _)) = sftp::stat(&conn, &p).await {
                return self.drop_on_err(server_id, sftp::remove_recursive(&conn, &p).await);
            }
        }
        Ok(()) // déjà absent
    }

    /// Installe UN OU PLUSIEURS mods ficsit en une opération (tâche de fond) : résout chaque mod
    /// avec SML et dépendances, **dédoublonne** les artefacts partagés (SML, libs communes),
    /// télécharge tout, **arrête le serveur UNE fois**, écrit dans `Mods/`, **redémarre UNE fois**.
    /// Progression via `CoreEvent::ModInstallProgress` (`tid`). `items` = (référence, id de version).
    pub async fn run_ficsit_install(&self, server_id: i64, items: Vec<(String, String)>, tid: String) {
        if let Err(e) = self.ficsit_install_inner(server_id, &items, &tid).await {
            let _ = self.events.send(CoreEvent::ModInstallProgress(ModInstallProgress {
                id: tid,
                phase: "error".into(),
                mod_name: install_label(&items),
                done: 0,
                total: 0,
                status: "error".into(),
                error: Some(e.to_string()),
            }));
        }
    }

    pub(crate) async fn ficsit_install_inner(
        &self,
        server_id: i64,
        items: &[(String, String)],
        tid: &str,
    ) -> Result<()> {
        let label = install_label(items);
        self.mod_progress(tid, &label, "resolving", 0, 0, "active");

        // Résolution de tous les mods → artefacts LinuxServer, DÉDOUBLONNÉS par référence : SML et
        // dépendances communes ne sont téléchargés/écrits qu'une seule fois pour tout le lot.
        let mut by_ref: HashMap<String, ficsit::InstallArtifact> = HashMap::new();
        for (reference, version_id) in items {
            for a in ficsit::resolve_server_install(reference, version_id).await? {
                by_ref.entry(a.reference.clone()).or_insert(a);
            }
        }
        let artifacts: Vec<ficsit::InstallArtifact> = by_ref.into_values().collect();
        let total = artifacts.len() as u64;

        // 1. Téléchargement (avec vérification d'intégrité sha256).
        let mut blobs: Vec<(String, Vec<u8>)> = Vec::with_capacity(artifacts.len());
        for (i, a) in artifacts.iter().enumerate() {
            self.mod_progress(tid, &label, "downloading", i as u64, total, "active");
            let bytes = ficsit::download(&a.link, a.hash.as_deref()).await?;
            blobs.push((a.reference.clone(), bytes));
        }

        // 2. Dossier des mods (sondé + persisté).
        let mods_dir = self.ficsit_mods_dir(server_id).await?;
        let mods_dir = mods_dir.trim_end_matches('/').to_string();

        // 3. Arrêt du serveur (fichiers .so/.pak verrouillés tant qu'il tourne) + attente offline.
        self.mod_progress(tid, &label, "stopping", 0, total, "active");
        self.power_action(server_id, "stop").await?;
        self.wait_offline(server_id).await;

        // 4. Écriture SFTP : chaque artefact (zip) est extrait dans `Mods/<reference>/`.
        let conn = self.sftp.ensure(&self.api, &self.token()?, server_id).await?;
        for (i, (art_ref, bytes)) in blobs.iter().enumerate() {
            self.mod_progress(tid, &label, "uploading", i as u64, total, "active");
            let files = crate::archive::extract_all(
                bytes,
                crate::archive::ArchiveKind::Zip,
                EXTRACT_MAX_ENTRIES,
                EXTRACT_MAX_TOTAL,
            )
            .map_err(Error::Unexpected)?;
            let dest = format!("{mods_dir}/{art_ref}");
            sftp::ensure_dir(&conn, &dest).await;
            for (rel, data) in files {
                // `extract_all` a déjà écarté les chemins dangereux (anti zip-slip).
                let path = format!("{dest}/{rel}");
                if let Some((parent, _)) = path.rsplit_once('/') {
                    sftp::ensure_dir(&conn, parent).await;
                }
                self.drop_on_err(server_id, sftp::write_bytes(&conn, &path, &data).await)?;
            }
        }

        // 5. Redémarrage + fin.
        self.mod_progress(tid, &label, "restarting", total, total, "active");
        let _ = self.power_action(server_id, "start").await;
        self.mod_progress(tid, &label, "done", total, total, "done");
        Ok(())
    }

    /// Attend (borné ~24 s) que le serveur soit hors ligne après un stop, pour écrire sans verrou.
    /// Un GET `/live` par tour ; repli sur l'échantillon WebSocket si l'endpoint échoue.
    async fn wait_offline(&self, server_id: i64) {
        for _ in 0..12 {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let state = match self.server_live(server_id).await {
                Ok(live) => Some(live.state),
                Err(_) => match self.sample_stats(server_id).await {
                    Ok(Some(s)) => Some(s.state),
                    Ok(None) | Err(_) => return,
                },
            };
            if state.as_deref() == Some("offline") {
                return;
            }
        }
    }

    fn mod_progress(&self, tid: &str, name: &str, phase: &str, done: u64, total: u64, status: &str) {
        let _ = self.events.send(CoreEvent::ModInstallProgress(ModInstallProgress {
            id: tid.to_string(),
            phase: phase.to_string(),
            mod_name: name.to_string(),
            done,
            total,
            status: status.to_string(),
            error: None,
        }));
    }

    // --- Filet de sécurité : backups & snapshots ---------------------------

    /// Backups quotidiens automatiques d'un serveur (récents d'abord).
    pub async fn list_backups(&self, id: i64) -> Result<Vec<Backup>> {
        self.api.list_backups(&self.token()?, id).await
    }

    /// Snapshots (points de sauvegarde à la demande) de l'utilisateur courant.
    pub async fn list_snapshots(&self) -> Result<Vec<Snapshot>> {
        let token = self.token()?;
        let user_id = self.user_id().await?;
        self.api.list_snapshots(&token, user_id).await
    }

    /// Crée un snapshot du serveur (filet AVANT une intervention). Renvoie l'`job_id` asynchrone.
    pub async fn create_snapshot(&self, server_id: i64, name: &str) -> Result<i64> {
        let token = self.token()?;
        let user_id = self.user_id().await?;
        self.api.create_snapshot(&token, user_id, server_id, name).await
    }

    /// **Restaure** un snapshot sur un serveur (DESTRUCTIF). Renvoie l'`job_id` asynchrone.
    /// `keep_excluded` : laisse en place les fichiers que les sauvegardes excluent (journaux,
    /// verrous, `.bak`…) au lieu de les effacer.
    pub async fn restore_snapshot(&self, snapshot_id: i64, server_id: i64, keep_excluded: bool) -> Result<i64> {
        let token = self.token()?;
        let user_id = self.user_id().await?;
        self.api.restore_snapshot(&token, user_id, snapshot_id, server_id, keep_excluded).await
    }

    /// Lien de téléchargement signé d'un snapshot (24 h ; offre payante active requise). Jeton
    /// porteur : à ouvrir, jamais à afficher ni à journaliser.
    pub async fn snapshot_download_link(&self, snapshot_id: i64) -> Result<String> {
        let token = self.token()?;
        let user_id = self.user_id().await?;
        self.api.snapshot_download_link(&token, user_id, snapshot_id).await
    }

    /// Supprime définitivement un snapshot. Renvoie l'`job_id` asynchrone.
    pub async fn delete_snapshot(&self, snapshot_id: i64) -> Result<i64> {
        let token = self.token()?;
        let user_id = self.user_id().await?;
        self.api.delete_snapshot(&token, user_id, snapshot_id).await
    }

    /// **Restaure** un backup quotidien sur un serveur (DESTRUCTIF). `keep_excluded` : voir
    /// [`Self::restore_snapshot`].
    pub async fn restore_backup(&self, server_id: i64, backup_id: i64, keep_excluded: bool) -> Result<()> {
        self.api.restore_backup(&self.token()?, server_id, backup_id, keep_excluded).await
    }

    /// Lien de téléchargement signé d'un backup quotidien (24 h). Jeton porteur : à ouvrir,
    /// jamais à afficher ni à journaliser.
    pub async fn backup_download_link(&self, server_id: i64, backup_id: i64) -> Result<String> {
        self.api.backup_download_link(&self.token()?, server_id, backup_id).await
    }

    // --- Console WebSocket -------------------------------------------------

    pub fn console_connect(&self, conn_id: String, server_id: i64) -> Result<()> {
        let token = self.token()?;
        self.console
            .connect(self.api.clone(), token, conn_id, server_id, false);
        Ok(())
    }

    pub fn console_disconnect(&self, conn_id: &str) {
        self.console.disconnect(conn_id);
    }

    /// Ouvre une connexion monitor éphémère et renvoie le premier échantillon de stats
    /// (CPU/RAM/disque instantanés), ou `None` si le serveur est hors ligne/hiberné.
    /// Préférer [`Self::server_live`] (un GET, sans WebSocket) ; reste le **repli** quand `/live`
    /// échoue, et la source de l'aperçu mobile (état `running`/`offline` façon Wings).
    pub async fn sample_stats(&self, server_id: i64) -> Result<Option<ConsoleStats>> {
        let token = self.token()?;
        let conn_id = format!("sample:{server_id}:{}", now_secs());
        let mut rx = self.events.subscribe();
        self.console
            .connect(self.api.clone(), token, conn_id.clone(), server_id, true);

        let result = tokio::time::timeout(std::time::Duration::from_secs(6), async {
            loop {
                match rx.recv().await {
                    Ok(CoreEvent::ConsoleStats(s)) if s.conn_id == conn_id => return Some(s),
                    Ok(_) => continue,
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return None,
                }
            }
        })
        .await
        .ok()
        .flatten();

        self.console.disconnect(&conn_id);
        Ok(result)
    }

    // --- SFTP --------------------------------------------------------------

    /// Évince la session SFTP en cache si l'opération a échoué. Une session poolée peut mourir
    /// (idle timeout, redémarrage serveur) et resterait sinon empoisonnée pour TOUS les appels
    /// fichier suivants ; au prochain appel, `ensure` en rouvre une neuve.
    /// Purge la session **uniquement** si elle est morte.
    ///
    /// L'ancien comportement purgeait sur n'importe quelle erreur : un simple « fichier
    /// introuvable » fermait la connexion SSH et imposait une poignée de main complète à
    /// l'opération suivante — pour rien.
    fn drop_on_err<T>(&self, id: i64, r: Result<T>) -> Result<T> {
        if let Err(e) = &r {
            if sftp::is_session_dead(e) {
                self.sftp.drop_session(id);
            }
        }
        r
    }

    /// Exécute une opération SFTP en la **rejouant une fois** si la session était morte.
    ///
    /// C'est le point unique de résilience : `ensure()` sert le pool sans pouvoir vérifier qu'une
    /// session est encore vivante — seule une opération le révèle. Plutôt que de laisser chaque
    /// appelant retenter (ce que presque aucun ne faisait, d'où des échecs systématiques après
    /// chaque veille du téléphone ou passage en arrière-plan), la reprise vit ici.
    ///
    /// `op` est appelée au plus deux fois : elle doit donc être **rejouable**. Ne passent
    /// délibérément pas par ici :
    /// - les **transferts** (`run_sftp_upload/download`), qui consomment un flux et gèrent leur
    ///   propre reprise à l'offset ;
    /// - les **séquences transactionnelles** — installation de mods Factorio/ficsit, extraction
    ///   d'archive, téléchargement groupé en zip. Rejouer une séquence à moitié appliquée
    ///   réécrirait des fichiers déjà posés ou dupliquerait des entrées ; mieux vaut un échec
    ///   franc qu'une reprise qui laisse le serveur dans un état imprévu. Ces opérations
    ///   bénéficient tout de même de la purge ciblée de `drop_on_err` et du keepalive.
    async fn with_sftp<T, F, Fut>(&self, id: i64, op: F) -> Result<T>
    where
        F: Fn(std::sync::Arc<sftp::SftpConn>) -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let token = self.token()?;
        let conn = self.sftp.ensure(&self.api, &token, id).await?;
        match op(conn).await {
            Err(e) if sftp::is_session_dead(&e) => {
                self.sftp.drop_session(id);
                let fresh = self.sftp.ensure(&self.api, &token, id).await?;
                op(fresh).await
            }
            other => other,
        }
    }

    pub async fn sftp_list(&self, id: i64, path: &str) -> Result<Vec<SftpEntry>> {
        self.with_sftp(id, |conn| async move { sftp::list(&conn, path).await })
            .await
    }

    pub async fn sftp_read_text(&self, id: i64, path: &str) -> Result<String> {
        self.with_sftp(id, |conn| async move { sftp::read_text(&conn, path).await })
            .await
    }

    pub async fn sftp_write_text(&self, id: i64, path: &str, content: &str) -> Result<()> {
        self.with_sftp(id, |conn| async move { sftp::write_text(&conn, path, content).await })
            .await
    }


    /// Taille d'un fichier distant, sans le lire — pour dimensionner un téléchargement.
    pub async fn sftp_file_size(&self, id: i64, path: &str) -> Result<u64> {
        self.with_sftp(id, |conn| async move { sftp::file_size(&conn, path).await })
            .await
    }

    /// Lit une tranche d'un fichier distant, pour un téléchargement à progression visible.
    ///
    /// `len` vient du frontend : il est plafonné ici, faute de quoi une valeur aberrante ferait
    /// allouer d'un coup autant de mémoire — dans un process mobile dont la mémoire est
    /// justement la contrainte qui a motivé le découpage.
    pub async fn sftp_read_range(&self, id: i64, path: &str, offset: u64, len: usize) -> Result<Vec<u8>> {
        const MAX_RANGE: usize = 8 * 1024 * 1024;
        let len = len.clamp(1, MAX_RANGE);
        self.with_sftp(id, |conn| async move {
            sftp::read_range(&conn, path, offset, len).await
        })
        .await
    }

    pub async fn sftp_mkdir(&self, id: i64, path: &str) -> Result<()> {
        self.with_sftp(id, |conn| async move { sftp::mkdir(&conn, path).await })
            .await
    }

    pub async fn sftp_delete(&self, id: i64, path: &str, is_dir: bool) -> Result<()> {
        self.with_sftp(id, |conn| async move { sftp::remove(&conn, path, is_dir).await })
            .await
    }

    pub async fn sftp_rename(&self, id: i64, from: &str, to: &str) -> Result<()> {
        self.with_sftp(id, |conn| async move { sftp::rename(&conn, from, to).await })
            .await
    }

    // --- SFTP « one-shot » local↔serveur (MCP) : binaire, sans event de progression --------------

    /// Téléverse un fichier **local** (binaire, sans la limite texte de `write_file`) vers un chemin
    /// distant précis. Crée le dossier parent au besoin. Renvoie la taille écrite. Pour le MCP local
    /// (déploiement de jars/resource packs depuis la machine qui exécute l'agent).
    pub async fn sftp_put_local(&self, id: i64, local_path: &str, remote_path: &str) -> Result<u64> {
        let data = tokio::fs::read(local_path)
            .await
            .map_err(|e| Error::Unexpected(format!("lecture du fichier local « {local_path} » : {e}")))?;
        if data.len() as u64 > MCP_TRANSFER_CAP {
            return Err(Error::Unexpected("fichier trop volumineux (> 512 Mio).".into()));
        }
        let conn = self.sftp.ensure(&self.api, &self.token()?, id).await?;
        let parent = parent_dir(remote_path);
        if !parent.is_empty() && parent != "/" {
            sftp::ensure_dir(&conn, &parent).await;
        }
        self.drop_on_err(id, sftp::write_bytes(&conn, remote_path, &data).await)?;
        Ok(data.len() as u64)
    }

    /// Télécharge un fichier distant (binaire) vers un chemin **local**. Crée le dossier parent local
    /// au besoin. Renvoie la taille écrite.
    pub async fn sftp_get_local(&self, id: i64, remote_path: &str, local_path: &str) -> Result<u64> {
        let data = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, remote_path, MCP_TRANSFER_CAP).await })
            .await?;
        if let Some(parent) = std::path::Path::new(local_path).parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }
        tokio::fs::write(local_path, &data)
            .await
            .map_err(|e| Error::Unexpected(format!("écriture du fichier local « {local_path} » : {e}")))?;
        Ok(data.len() as u64)
    }

    /// Remplace **toutes** les occurrences de `find` par `replace` dans un fichier texte distant,
    /// SANS jamais exposer le contenu (donc sûr même si le fichier contient des secrets, contrairement
    /// à read_file→write_file qui réécrirait `[SECRET]` par-dessus). Renvoie le nombre de remplacements.
    pub async fn sftp_edit_text(&self, id: i64, path: &str, find: &str, replace: &str) -> Result<usize> {
        if find.is_empty() {
            return Err(Error::Unexpected("`find` ne peut pas être vide.".into()));
        }
        let content = self
            .with_sftp(id, |conn| async move { sftp::read_text(&conn, path).await })
            .await?;
        let count = content.matches(find).count();
        if count == 0 {
            return Err(Error::Unexpected(format!(
                "`find` introuvable dans « {path} » — aucun remplacement (vérifie l'espacement exact)."
            )));
        }
        let updated = content.replace(find, replace);
        let body = updated.as_str();
        self.with_sftp(id, |conn| async move { sftp::write_text(&conn, path, body).await })
            .await?;
        Ok(count)
    }

    /// Métadonnées d'un fichier distant : `(is_dir, taille, sha256)` — pour vérifier qu'un upload a
    /// réussi / correspond (le hash est vide pour un dossier). Lit le fichier pour le hash.
    pub async fn sftp_stat_info(&self, id: i64, path: &str) -> Result<(bool, u64, String)> {
        use sha2::Digest;
        let (is_dir, size) = self
            .with_sftp(id, |conn| async move { sftp::stat(&conn, path).await })
            .await?;
        if is_dir {
            return Ok((true, size, String::new()));
        }
        let data = self
            .with_sftp(id, |conn| async move {
                sftp::read_bytes(&conn, path, MCP_TRANSFER_CAP).await
            })
            .await?;
        let hash = util::hex(&sha2::Sha256::digest(&data));
        Ok((false, data.len() as u64, hash))
    }

    // --- Transferts (upload / download / zip) : suivis via `CoreEvent::SftpProgress` --------------

    /// Téléverse un fichier local (transfert suivi). `tid` = id de transfert fourni par le front pour
    /// corréler les events de progression. À lancer en tâche de fond (fire-and-forget).
    pub async fn run_sftp_upload(&self, id: i64, local: &str, remote_dir: &str, tid: &str) {
        let name = base_name(local);
        let tx = self.events.clone();
        let (tid_s, name_s) = (tid.to_string(), name.clone());
        let mut last = 0u64;
        let mut on = move |done: u64, total: u64| {
            if done == total || done - last >= PROGRESS_STEP {
                last = done;
                let _ = tx.send(CoreEvent::SftpProgress(SftpProgress {
                    id: tid_s.clone(),
                    name: name_s.clone(),
                    direction: "up".into(),
                    done,
                    total,
                    status: "active".into(),
                    error: None,
                    ..Default::default()
                }));
            }
        };
        let res = async {
            let conn = self.sftp.ensure(&self.api, &self.token()?, id).await?;
            let r = sftp::upload(&conn, local, remote_dir, &mut on).await;
            self.drop_on_err(id, r)
        }
        .await;
        self.emit_transfer_end(tid, &name, "up", res.err());
    }

    /// Téléverse depuis un **fichier déjà ouvert** (transfert suivi, events `SftpProgress`).
    ///
    /// Pour les frontends sans chemin local : le mobile obtient un descripteur du système et le
    /// convertit en `File`. Le transfert reste natif de bout en bout.
    pub async fn run_sftp_upload_stream(
        &self,
        id: i64,
        src: tokio::fs::File,
        name: &str,
        total: u64,
        remote_dir: &str,
        tid: &str,
    ) {
        let tx = self.events.clone();
        let (tid_s, name_s) = (tid.to_string(), name.to_string());
        let mut last = 0u64;
        let mut on = move |done: u64, total: u64| {
            if done == total || done - last >= PROGRESS_STEP {
                last = done;
                let _ = tx.send(CoreEvent::SftpProgress(SftpProgress {
                    id: tid_s.clone(),
                    name: name_s.clone(),
                    direction: "up".into(),
                    done,
                    total,
                    status: "active".into(),
                    error: None,
                    ..Default::default()
                }));
            }
        };
        // Le nom vient du système hôte et n'est pas de confiance : `upload()` était protégé par
        // `Path::file_name()`, ce chemin-ci ne l'était pas.
        let safe = match sftp::safe_file_name(name) {
            Ok(n) => n,
            Err(e) => {
                self.emit_transfer_end(tid, name, "up", Some(e));
                return;
            }
        };
        let remote = if remote_dir.ends_with('/') {
            format!("{remote_dir}{safe}")
        } else {
            format!("{remote_dir}/{safe}")
        };
        // Drapeau d'annulation publié le temps du transfert : `cancel_transfer(tid)` le lève.
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.transfer_cancels
            .lock()
            .unwrap()
            .insert(tid.to_string(), cancel.clone());

        let res = self
            .upload_with_resume(id, src, &remote, total, &mut on, &cancel)
            .await;

        self.transfer_cancels.lock().unwrap().remove(tid);
        self.emit_transfer_end(tid, name, "up", res.err());
    }

    /// Demande l'arrêt d'un transfert en cours. Sans effet s'il est déjà terminé.
    ///
    /// L'arrêt est coopératif : le transfert vérifie le drapeau entre deux blocs. Un envoi bloqué
    /// dans une lecture qui ne rend jamais la main ne s'arrêtera donc qu'à la fin de celle-ci —
    /// mais l'interface, elle, cesse immédiatement de le présenter comme actif.
    pub fn cancel_transfer(&self, tid: &str) {
        if let Some(flag) = self.transfer_cancels.lock().unwrap().get(tid) {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Publie le drapeau d'annulation d'un transfert le temps de son exécution.
    fn register_cancel(&self, tid: &str) -> Arc<std::sync::atomic::AtomicBool> {
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.transfer_cancels
            .lock()
            .unwrap()
            .insert(tid.to_string(), cancel.clone());
        cancel
    }

    fn unregister_cancel(&self, tid: &str) {
        self.transfer_cancels.lock().unwrap().remove(tid);
    }

    /// Télécharge `remote` vers `local` en **reprenant à l'offset** si la session meurt en route
    /// (pendant de [`Self::upload_with_resume`]). La source de vérité de la reprise est ce que le
    /// fichier local contient réellement.
    pub(crate) async fn download_with_resume(
        &self,
        id: i64,
        remote: &str,
        local: &str,
        on: &mut impl FnMut(u64, u64),
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<()> {
        const MAX_RESUMES: u32 = 5;
        let token = self.token()?;
        let mut dst = tokio::fs::File::create(local)
            .await
            .map_err(|e| Error::Unexpected(format!("écriture locale: {e}")))?;
        let mut start = 0u64;
        let mut resumes = 0u32;
        loop {
            let conn = self.sftp.ensure(&self.api, &token, id).await?;
            match sftp::download_from(&conn, remote, &mut dst, start, on, cancel).await {
                Ok(_) => return Ok(()),
                Err(e) if cancel.load(std::sync::atomic::Ordering::Relaxed) => return Err(e),
                Err(e) if sftp::is_session_dead(&e) && resumes < MAX_RESUMES => {
                    resumes += 1;
                    self.sftp.drop_session(id);
                    tracing::warn!(server = id, remote, resumes, "session SFTP perdue pendant le téléchargement : reprise à l'offset");
                    use tokio::io::AsyncWriteExt;
                    let _ = dst.flush().await;
                    start = dst.metadata().await.map(|m| m.len()).unwrap_or(0);
                }
                Err(e) => {
                    if sftp::is_session_dead(&e) {
                        self.sftp.drop_session(id);
                    }
                    return Err(e);
                }
            }
        }
    }

    /// Envoie `src` vers `remote` en **reprenant à l'offset** si la session meurt en route.
    ///
    /// Sans reprise, une coupure au bout de 200 Mio perd les 200 Mio. Or c'est le cas *normal*
    /// sur mobile : l'écran s'éteint ou l'utilisateur change d'app, Android coupe le réseau, et la
    /// session SFTP meurt en plein transfert. À chaque tentative, on redemande au serveur la
    /// taille réellement reçue et on repart de là — ce qui évite aussi bien de renvoyer que de
    /// dupliquer des octets, quel que soit l'endroit exact où la connexion a lâché.
    async fn upload_with_resume(
        &self,
        id: i64,
        mut src: tokio::fs::File,
        remote: &str,
        total: u64,
        on: &mut impl FnMut(u64, u64),
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<()> {
        /// Reprises successives avant d'abandonner. Au-delà, c'est que la connexion ne tient pas :
        /// insister ne ferait que rouvrir des sessions pour rien.
        const MAX_RESUMES: u32 = 5;

        let token = self.token()?;
        let mut start = 0u64;
        let mut resumes = 0u32;

        loop {
            let conn = self.sftp.ensure(&self.api, &token, id).await?;
            match sftp::upload_stream_from(&conn, &mut src, remote, start, total, on, cancel).await {
                Ok(_) => return Ok(()),
                // Une annulation ne se reprend pas : c'est une décision de l'utilisateur.
                Err(e) if cancel.load(std::sync::atomic::Ordering::Relaxed) => return Err(e),
                Err(e) if sftp::is_session_dead(&e) && resumes < MAX_RESUMES => {
                    resumes += 1;
                    self.sftp.drop_session(id);
                    tracing::warn!(
                        server = id,
                        remote,
                        resumes,
                        "session SFTP perdue pendant l'envoi : reprise à l'offset"
                    );
                    // Source de vérité : ce que le serveur a effectivement écrit. Se fier au
                    // compteur local surestimerait l'avancement (le dernier bloc a pu ne pas
                    // arriver) et laisserait un trou dans le fichier.
                    let fresh = self.sftp.ensure(&self.api, &token, id).await?;
                    start = sftp::file_size(&fresh, remote).await.unwrap_or(0);
                    // Le serveur n'a rien gardé : on repart de zéro plutôt que d'échouer.
                    if start > total && total > 0 {
                        start = 0;
                    }
                }
                Err(e) => {
                    if sftp::is_session_dead(&e) {
                        self.sftp.drop_session(id);
                    }
                    return Err(e);
                }
            }
        }
    }

    /// Télécharge un fichier distant vers `local` (transfert suivi, annulable, avec reprise).
    pub async fn run_sftp_download(&self, id: i64, remote: &str, local: &str, tid: &str) {
        let name = base_name(remote);
        let tx = self.events.clone();
        let (tid_s, name_s) = (tid.to_string(), name.clone());
        let mut last = 0u64;
        let mut on = move |done: u64, total: u64| {
            // `saturating_sub` : après une reprise, l'avancement repart de ce que le fichier local
            // contient réellement.
            if done == total || done.saturating_sub(last) >= PROGRESS_STEP {
                last = done;
                let _ = tx.send(CoreEvent::SftpProgress(SftpProgress {
                    id: tid_s.clone(),
                    name: name_s.clone(),
                    direction: "down".into(),
                    done,
                    total,
                    status: "active".into(),
                    error: None,
                    ..Default::default()
                }));
            }
        };
        let cancel = self.register_cancel(tid);
        let res = self.download_with_resume(id, remote, local, &mut on, &cancel).await;
        self.unregister_cancel(tid);
        self.emit_transfer_end(tid, &name, "down", res.err());
    }

    /// Archive `.zip` construite **par l'appareil** (SFTP récursif) : repli du téléchargement
    /// groupé quand le serveur ne peut pas compresser (voir `server_files`).
    async fn build_zip(
        &self,
        id: i64,
        paths: &[String],
        local_zip: &str,
        tid: &str,
        name: &str,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<()> {
        use std::io::Write;
        let _ = self.events.send(CoreEvent::SftpProgress(SftpProgress {
            id: tid.to_string(),
            name: name.to_string(),
            direction: "down".into(),
            status: "active".into(),
            phase: Some("local_zip".into()),
            ..Default::default()
        }));
        let conn = self.sftp.ensure(&self.api, &self.token()?, id).await?;
        let parent = paths.first().map(|p| parent_dir(p)).unwrap_or_else(|| "/".to_string());
        // Collecte des fichiers : (chemin distant complet, nom dans le zip, taille).
        let mut items: Vec<(String, String, u64)> = Vec::new();
        for p in paths {
            let (is_dir, size) = self.drop_on_err(id, sftp::stat(&conn, p).await)?;
            if is_dir {
                for (full, sz) in self.drop_on_err(id, sftp::walk(&conn, p).await)? {
                    let rel = rel_to(&full, &parent);
                    items.push((full, rel, sz));
                }
            } else {
                items.push((p.clone(), base_name(p), size));
            }
        }
        let total: u64 = items.iter().map(|(_, _, s)| s).sum();
        let file = std::fs::File::create(local_zip)
            .map_err(|e| Error::Unexpected(format!("création du zip: {e}")))?;
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let tx = self.events.clone();
        let mut done = 0u64;
        for (full, rel, size) in items {
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(Error::Unexpected("Transfert annulé.".into()));
            }
            zip.start_file(&rel, opts).map_err(|e| Error::Unexpected(format!("zip: {e}")))?;
            let bytes = self.drop_on_err(id, sftp::read_bytes(&conn, &full, u64::MAX).await)?;
            zip.write_all(&bytes).map_err(|e| Error::Unexpected(format!("zip: {e}")))?;
            done += size;
            let _ = tx.send(CoreEvent::SftpProgress(SftpProgress {
                id: tid.to_string(),
                name: name.to_string(),
                direction: "down".into(),
                done,
                total,
                status: "active".into(),
                error: None,
                phase: Some("local_zip".into()),
                ..Default::default()
            }));
        }
        zip.finish().map_err(|e| Error::Unexpected(format!("zip: {e}")))?;
        Ok(())
    }

    fn emit_transfer_end(&self, tid: &str, name: &str, dir: &str, err: Option<Error>) {
        let (status, error) = match err {
            Some(e) => ("error", Some(e.to_string())),
            None => ("done", None),
        };
        let _ = self.events.send(CoreEvent::SftpProgress(SftpProgress {
            id: tid.to_string(),
            name: name.to_string(),
            direction: dir.to_string(),
            done: 0,
            total: 0,
            status: status.to_string(),
            error,
            ..Default::default()
        }));
    }

    // --- Archives (lecture seule) : .zip / .tar / .tar.gz / .gz -----------------------------------

    /// Liste les entrées d'une archive distante (.zip/.tar/.tar.gz) sans l'extraire sur disque.
    pub async fn sftp_archive_list(&self, id: i64, path: &str) -> Result<Vec<archive::ArchiveEntry>> {
        let kind = archive::kind_from_name(path)
            .ok_or_else(|| Error::Unexpected("Format d'archive non reconnu.".into()))?;
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, ARCHIVE_CAP).await })
            .await?;
        archive::list(&bytes, kind).map_err(Error::Unexpected)
    }

    /// Contenu TEXTE d'une entrée d'archive (pour l'affichage lecture seule).
    pub async fn sftp_archive_read_text(&self, id: i64, path: &str, entry: &str) -> Result<String> {
        let kind = archive::kind_from_name(path)
            .ok_or_else(|| Error::Unexpected("Format d'archive non reconnu.".into()))?;
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, ARCHIVE_CAP).await })
            .await?;
        let raw = archive::extract(&bytes, kind, entry).map_err(Error::Unexpected)?;
        String::from_utf8(raw)
            .map_err(|_| Error::Unexpected("Entrée binaire (non affichable).".into()))
    }

    /// Contenu TEXTE d'un `.gz` seul (ex. `latest.log.gz`), décompressé.
    pub async fn sftp_gz_text(&self, id: i64, path: &str) -> Result<String> {
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, ARCHIVE_CAP).await })
            .await?;
        let raw = archive::gunzip(&bytes).map_err(Error::Unexpected)?;
        String::from_utf8(raw)
            .map_err(|_| Error::Unexpected("Contenu binaire (non affichable).".into()))
    }

    /// Lit une image distante et la renvoie en **data-URI** base64 (`data:image/png;base64,…`)
    /// pour l'aperçu intégré. Type MIME déduit de l'extension, plafond `IMAGE_CAP`.
    pub async fn sftp_read_data_uri(&self, id: i64, path: &str) -> Result<String> {
        use base64::Engine as _;
        let mime = image_mime(path)
            .ok_or_else(|| Error::Unexpected("Format d'image non reconnu.".into()))?;
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, IMAGE_CAP).await })
            .await?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Ok(format!("data:{mime};base64,{b64}"))
    }

    /// Décode un fichier NBT distant (`.dat`, `level.dat`, playerdata, `.nbt`/`.schem`) en arbre
    /// typé (lecture seule). Décompression gzip/zlib/brut gérée par `nbt::to_tree`.
    pub async fn sftp_nbt_tree(&self, id: i64, path: &str) -> Result<nbt::NbtNode> {
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, NBT_CAP).await })
            .await?;
        nbt::to_tree(&bytes).map_err(Error::Unexpected)
    }

    /// Inspection LECTURE SEULE d'une région `.mca` (chunks générés / corrompus) — réutilise
    /// l'outil monde `inspect_region`. Renvoie un rapport texte lisible.
    pub async fn sftp_inspect_region(&self, id: i64, path: &str) -> Result<String> {
        crate::world::inspect_region(self, id, path).await.map_err(Error::Unexpected)
    }

    /// Liste les chunks générés d'une région `.mca` (coordonnées de chunk GLOBALES + taille).
    pub async fn sftp_region_chunks(&self, id: i64, path: &str) -> Result<Vec<RegionChunk>> {
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, REGION_CAP).await })
            .await?;
        let (rx, rz) = crate::world::region_coords(path);
        Ok(mca::chunks(&bytes)
            .into_iter()
            .map(|c| RegionChunk {
                x: rx.unwrap_or(0) * 32 + c.local_x as i64,
                z: rz.unwrap_or(0) * 32 + c.local_z as i64,
                size: c.len as u64,
                timestamp: c.timestamp,
                corrupt: c.corrupt,
            })
            .collect())
    }

    /// Télécharge la région et extrait les octets NBT décompressés d'UN chunk (coords GLOBALES).
    async fn read_chunk_nbt(&self, id: i64, path: &str, x: i64, z: i64) -> Result<Vec<u8>> {
        let (rx, rz) = crate::world::region_coords(path);
        let lx = x - rx.unwrap_or(0) * 32;
        let lz = z - rz.unwrap_or(0) * 32;
        if !(0..32).contains(&lx) || !(0..32).contains(&lz) {
            return Err(Error::Unexpected("chunk hors de cette région".into()));
        }
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, REGION_CAP).await })
            .await?;
        mca::chunk_nbt(&bytes, lx as usize, lz as usize).map_err(Error::Unexpected)
    }

    /// Arbre NBT typé d'UN chunk d'une région `.mca` (coordonnées de chunk GLOBALES).
    pub async fn sftp_region_chunk_tree(&self, id: i64, path: &str, x: i64, z: i64) -> Result<nbt::NbtNode> {
        let chunk = self.read_chunk_nbt(id, path, x, z).await?;
        nbt::to_tree(&chunk).map_err(Error::Unexpected)
    }

    /// SNBT (`/data`) d'un fichier NBT distant (`.dat`…) — fidèle, pour la vue/copie.
    pub async fn sftp_nbt_snbt(&self, id: i64, path: &str) -> Result<String> {
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, NBT_CAP).await })
            .await?;
        nbt::to_snbt(&bytes).map_err(Error::Unexpected)
    }

    /// SNBT (`/data`) d'UN chunk d'une région `.mca` (coordonnées GLOBALES).
    pub async fn sftp_region_chunk_snbt(&self, id: i64, path: &str, x: i64, z: i64) -> Result<String> {
        let chunk = self.read_chunk_nbt(id, path, x, z).await?;
        nbt::to_snbt(&chunk).map_err(Error::Unexpected)
    }

    /// Extrait UNE entrée d'archive vers un fichier local (téléchargement d'une entrée).
    pub async fn sftp_extract_entry(&self, id: i64, path: &str, entry: &str, local: &str) -> Result<()> {
        let kind = archive::kind_from_name(path)
            .ok_or_else(|| Error::Unexpected("Format d'archive non reconnu.".into()))?;
        let bytes = self
            .with_sftp(id, |conn| async move { sftp::read_bytes(&conn, path, ARCHIVE_CAP).await })
            .await?;
        let raw = archive::extract(&bytes, kind, entry).map_err(Error::Unexpected)?;
        tokio::fs::write(local, raw)
            .await
            .map_err(|e| Error::Unexpected(format!("écriture locale: {e}")))
    }

    /// Recherche RÉCURSIVE (bornée) de fichiers/dossiers par sous-chaîne de nom sous `root`.
    /// Renvoie `(résultats, tronqué)`.
    pub async fn sftp_search(&self, id: i64, root: &str, query: &str) -> Result<(Vec<SftpEntry>, bool)> {
        self.with_sftp(id, |conn| async move {
            sftp::search(&conn, root, query, SEARCH_MAX_RESULTS, SEARCH_MAX_SCAN).await
        })
        .await
    }

    /// Extrait une archive distante (`.zip`/`.tar`/`.tar.gz`) DANS `dest_dir` sur le serveur (via
    /// SFTP). Anti zip-slip + plafonds (voir `archive::extract_all`). Renvoie le nombre de fichiers.
    pub async fn sftp_extract_archive(&self, id: i64, archive_path: &str, dest_dir: &str) -> Result<usize> {
        let kind = archive::kind_from_name(archive_path)
            .ok_or_else(|| Error::Unexpected("Format d'archive non reconnu.".into()))?;
        let conn = self.sftp.ensure(&self.api, &self.token()?, id).await?;
        let bytes = self.drop_on_err(id, sftp::read_bytes(&conn, archive_path, ARCHIVE_CAP).await)?;
        let files = archive::extract_all(&bytes, kind, EXTRACT_MAX_ENTRIES, EXTRACT_MAX_TOTAL)
            .map_err(Error::Unexpected)?;
        let mut ensured: std::collections::HashSet<String> = std::collections::HashSet::new();
        let count = files.len();
        for (name, data) in files {
            let target = path_join(dest_dir, &name);
            let dir = parent_dir(&target);
            if ensured.insert(dir.clone()) {
                sftp::ensure_dir(&conn, &dir).await;
            }
            self.drop_on_err(id, sftp::write_bytes(&conn, &target, &data).await)?;
        }
        Ok(count)
    }

    /// Transfert simple AWAITÉ (sans progression) — usage INTERNE (world.rs : réparation `.mca`).
    pub(crate) async fn sftp_download_file(&self, id: i64, remote: &str, local: &str) -> Result<()> {
        let conn = self.sftp.ensure(&self.api, &self.token()?, id).await?;
        let mut noop = |_: u64, _: u64| {};
        self.drop_on_err(id, sftp::download(&conn, remote, local, &mut noop).await)
    }

    pub(crate) async fn sftp_upload_file(&self, id: i64, local: &str, remote_dir: &str) -> Result<String> {
        let conn = self.sftp.ensure(&self.api, &self.token()?, id).await?;
        let mut noop = |_: u64, _: u64| {};
        self.drop_on_err(id, sftp::upload(&conn, local, remote_dir, &mut noop).await)
    }

    // --- Mot de passe SFTP (un par serveur) ---------------------------------

    /// Vérifie le mot de passe SFTP d'un serveur en ouvrant une session, puis l'enregistre dans le
    /// stockage sécurisé. Un mot de passe refusé n'est **pas** enregistré (`SftpAuth`). La session
    /// ouverte pour la vérification est gardée : l'opération suivante n'en rouvre pas une.
    pub async fn set_sftp_password(&self, id: i64, password: &str) -> Result<()> {
        // Collé depuis le panel : un retour à la ligne final n'appartient pas au mot de passe.
        let password = password.trim_end_matches(['\r', '\n']);
        if password.is_empty() {
            return Err(Error::SftpPasswordRequired);
        }
        let creds = self.api.get_sftp_creds(&self.token()?, id).await?;
        let conn =
            sftp::open(models::SftpCreds { password: password.to_string(), ..creds }, self.sftp.hosts())
                .await?;
        secrets::store_sftp_password(id, password)?;
        // Rattaché au compte actif : retirer ce compte effacera ce mot de passe.
        let owner = self.user_id().await.ok();
        let mut ids = self.sftp_saved.get();
        ids.insert(id, owner);
        self.sftp_saved.set(ids);
        self.sftp.insert(id, conn);
        Ok(())
    }

    /// Identité (empreinte de clé d'hôte) du serveur SFTP d'un serveur : celle mémorisée et, après
    /// un refus, celle que le serveur a présentée et que l'utilisateur peut accepter.
    pub async fn sftp_host_key(&self, id: i64) -> Result<SftpHostKey> {
        let creds = self.api.get_sftp_creds(&self.token()?, id).await?;
        let host = sftp::host_id(&creds);
        let known = self.sftp.hosts().get(&host);
        let pending = self.sftp.hosts().pending(&host);
        Ok(SftpHostKey {
            host,
            known_fingerprint: known.as_ref().map(|k| k.fingerprint.clone()),
            known_algorithm: known.map(|k| k.algorithm),
            presented_fingerprint: pending.as_ref().map(|p| p.0.clone()),
            presented_algorithm: pending.map(|p| p.1),
        })
    }

    /// Accepte la nouvelle empreinte présentée par le serveur SFTP d'un serveur (après un refus
    /// `SftpHostKeyChanged`). `fingerprint` doit être exactement celle présentée.
    pub async fn trust_sftp_host_key(&self, id: i64, fingerprint: &str) -> Result<()> {
        let creds = self.api.get_sftp_creds(&self.token()?, id).await?;
        self.sftp.hosts().trust_pending(&sftp::host_id(&creds), fingerprint)?;
        self.sftp.drop_session(id);
        Ok(())
    }

    /// Régénère le mot de passe SFTP et le renvoie, pour que l'utilisateur mette à jour ses autres
    /// clients SFTP. Il est celui du **compte** : il change pour tous ses serveurs. Rien à faire
    /// ici pour l'app : chaque nouvelle session relit le mot de passe par l'API, et les sessions
    /// ouvertes restent authentifiées. Un mot de passe de secours enregistré devient périmé, mais
    /// il n'est essayé qu'après celui de l'API.
    pub async fn regenerate_sftp_password(&self, id: i64) -> Result<String> {
        self.api.regenerate_sftp_password(&self.token()?, id).await
    }

    /// Oublie le mot de passe SFTP enregistré d'un serveur et ferme sa session.
    pub fn forget_sftp_password(&self, id: i64) -> Result<()> {
        secrets::delete_sftp_password(id)?;
        let mut ids = self.sftp_saved.get();
        ids.remove(id);
        self.sftp_saved.set(ids);
        self.sftp.drop_session(id);
        Ok(())
    }

    /// Un mot de passe SFTP est-il enregistré pour ce serveur ? (Sans lecture du trousseau.)
    pub fn has_sftp_password(&self, id: i64) -> bool {
        self.sftp_saved.with(|ids| ids.contains(id))
    }

    /// Supprime tous les mots de passe SFTP enregistrés (clé unique du service : ils partent avec
    /// elle). Un échec de suppression garde l'identifiant, pour réessayer à la prochaine.
    fn purge_sftp_passwords(&self) {
        self.sftp.clear();
        let mut idx = self.sftp_saved.get();
        let all = idx.all();
        idx.purge(&all, secrets::delete_sftp_password);
        self.sftp_saved.set(idx);
    }

    pub fn sftp_disconnect(&self, id: i64) {
        self.sftp.drop_session(id);
    }

    /// Publie un texte (log console, fichier) vers un service de paste public (mclo.gs, instance
    /// MineStrator, pastes.dev) et renvoie l'URL. Le contenu est **toujours anonymisé** (secrets/IP/
    /// e-mails) et débarrassé des couleurs ANSI avant l'envoi — publication publique = confidentialité
    /// obligatoire, indépendamment du réglage de redaction IA.
    pub async fn paste_upload(&self, service: &str, content: &str) -> Result<String> {
        let svc = paste::PasteService::from_id(service)
            .ok_or_else(|| Error::Unexpected("service de paste inconnu".into()))?;
        let clean = crate::redact::redact(&paste::strip_ansi(content));
        paste::upload(svc, &clean).await
    }
}

/// Plafond de lecture d'une archive en mémoire pour l'ouverture virtuelle (64 Mio).
const ARCHIVE_CAP: u64 = 64 * 1024 * 1024;
/// Plafond de lecture d'une image pour l'aperçu intégré data-URI (16 Mio).
const IMAGE_CAP: u64 = 16 * 1024 * 1024;
/// Plafond de lecture d'un fichier NBT (`.dat`…) pour le décodage en arbre (32 Mio).
const NBT_CAP: u64 = 32 * 1024 * 1024;
/// Plafond de lecture d'un fichier de région `.mca` (64 Mio ; largement au-dessus du réel).
const REGION_CAP: u64 = 64 * 1024 * 1024;

/// Chunk généré d'une région (coordonnées GLOBALES, taille, date, corruption), pour la carte UI.
#[derive(serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct RegionChunk {
    pub x: i64,
    pub z: i64,
    pub size: u64,
    /// Dernière écriture (epoch secondes ; 0 si absente).
    pub timestamp: u32,
    pub corrupt: bool,
}
/// Pas minimal (octets) entre deux events de progression d'un transfert (anti-spam du broadcast).
const PROGRESS_STEP: u64 = 512 * 1024;
/// Plafonds de `search_files` : résultats renvoyés et entrées explorées.
const SEARCH_MAX_RESULTS: usize = 200;
const SEARCH_MAX_SCAN: usize = 20_000;
/// Plafonds d'extraction d'archive (nb de fichiers, taille décompressée totale) — anti zip-bomb.
const EXTRACT_MAX_ENTRIES: usize = 4000;
const EXTRACT_MAX_TOTAL: u64 = 256 * 1024 * 1024;

/// Dossier des mods Factorio (racine SFTP — confirmé sur MineStrator).
const FACTORIO_MODS_DIR: &str = "/mods";

/// Plafond des transferts binaires « one-shot » MCP (upload/download local↔serveur, hash).
const MCP_TRANSFER_CAP: u64 = 512 * 1024 * 1024;

/// Dernier segment d'un chemin distant (nom de fichier/dossier).
fn base_name(p: &str) -> String {
    p.trim_end_matches('/').rsplit('/').next().unwrap_or(p).to_string()
}

/// Libellé lisible d'une installation ficsit : le nom du mod si un seul, sinon « N mods ».
fn install_label(items: &[(String, String)]) -> String {
    match items {
        [only] => only.0.clone(),
        _ => format!("{} mods", items.len()),
    }
}

/// Type MIME d'une image d'après son extension (aperçu data-URI) ; `None` si non-image.
fn image_mime(path: &str) -> Option<&'static str> {
    Some(match path.rsplit('.').next()?.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "svg" => "image/svg+xml",
        "avif" => "image/avif",
        _ => return None,
    })
}

/// Dossier parent d'un chemin distant (`/` à la racine).
fn parent_dir(p: &str) -> String {
    let t = p.trim_end_matches('/');
    match t.rfind('/') {
        None | Some(0) => "/".to_string(),
        Some(i) => t[..i].to_string(),
    }
}

/// Chemin `full` rendu relatif à `parent` (nom d'entrée dans le zip).
fn rel_to(full: &str, parent: &str) -> String {
    let parent = parent.trim_end_matches('/');
    full.strip_prefix(parent).unwrap_or(full).trim_start_matches('/').to_string()
}

/// Joint un dossier distant et un chemin relatif (nom d'entrée d'archive à extraire).
fn path_join(dir: &str, rel: &str) -> String {
    format!("{}/{}", dir.trim_end_matches('/'), rel.trim_start_matches('/'))
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}
