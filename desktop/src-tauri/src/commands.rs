//! Couche IPC : commandes exposées au webview. Chacune délègue au `Core`.
//! (Les arguments camelCase du frontend sont mappés en snake_case par Tauri.)

use minestrator_core::{
    BackupJob, CreateServerInput, CreatedServer, MyBoxCapacity, PauseOutcome, PlacementPlan,
    PlacementRequest, ServerCatalog, SnapshotJob,
    PanelSchedule, PanelScheduleInput,
    PanelTaskInput,
    PlayerInventory, PlayerProfile, PlayersPage, PlayersQuery,
    DiskSpace, DiskUsage, ExtractOutcome,
    Account, ActivityPage, ArchiveEntry, Backup, ChatReply, CliStatus, CopilotConfig, Core, Egg, Error, FicsitInstallItem,
    FicsitInstalledMod, FicsitModPage, FicsitVersion, GameSettings, InstalledItem, LiveLight,
    LivePlayers, MyBoxDetails, ServerLive, ServerProperties,
    MarketInstalledMod, MarketModPage, MarketModVersion, MarketPage, MarketVersion, McpConfig,
    MetricsHistory, ModInstallItem, NbtNode, PrivacyConfig, RegionChunk, ServerDetails,
    ServersOverview, SftpEntry, SftpHostKey, SmlVersion, Snapshot, SupervisorConfig, UserNotification, UserProfile,
    ContentUpdates, UpdateReport, UpdateSelection,
};
use serde_json::Value;
use std::sync::Arc;
use tauri::State;

// --- Authentification -----------------------------------------------------

#[tauri::command]
pub async fn validate_and_store_key(
    core: State<'_, Arc<Core>>,
    key: String,
) -> Result<UserProfile, Error> {
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err(Error::Unexpected("clé vide".into()));
    }
    core.sign_in(&key).await
}

#[tauri::command]
pub fn has_stored_key(core: State<'_, Arc<Core>>) -> Result<bool, Error> {
    core.has_key()
}

/// Profil du compte actif (et mise en cohérence de la liste des comptes).
#[tauri::command]
pub async fn get_user(core: State<'_, Arc<Core>>) -> Result<UserProfile, Error> {
    core.session_user().await
}

/// Retire le compte actif ; renvoie celui qui prend la relève (`null` : écran de connexion).
#[tauri::command]
pub async fn logout(core: State<'_, Arc<Core>>) -> Result<Option<Account>, Error> {
    core.sign_out().await
}

// --- Comptes (plusieurs comptes MineStrator) ---------------------------------

#[tauri::command]
pub fn accounts_list(core: State<'_, Arc<Core>>) -> Vec<Account> {
    core.accounts()
}

/// Ajoute un compte (clé validée par l'API, doublon refusé), rangé inactif.
#[tauri::command]
pub async fn account_add(core: State<'_, Arc<Core>>, key: String) -> Result<Account, Error> {
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err(Error::Unexpected("clé vide".into()));
    }
    core.add_account(&key).await
}

#[tauri::command]
pub async fn account_switch(core: State<'_, Arc<Core>>, id: i64) -> Result<Account, Error> {
    core.switch_account(id).await
}

/// Retire un compte ; renvoie le compte actif après l'opération (`null` : plus aucun).
#[tauri::command]
pub async fn account_remove(
    core: State<'_, Arc<Core>>,
    id: i64,
) -> Result<Option<Account>, Error> {
    core.remove_account(id).await
}

// --- Serveurs -------------------------------------------------------------

#[tauri::command]
pub async fn list_servers(core: State<'_, Arc<Core>>) -> Result<ServersOverview, Error> {
    core.list_servers().await
}

#[tauri::command]
pub async fn server_details(core: State<'_, Arc<Core>>, id: i64) -> Result<ServerDetails, Error> {
    core.server_details(id).await
}

#[tauri::command]
pub async fn live_light(core: State<'_, Arc<Core>>, id: i64) -> Result<LiveLight, Error> {
    core.live_light(id).await
}

/// État temps réel complet (consommation instantanée dont FlexCore, réseau, uptime).
#[tauri::command]
pub async fn server_live(core: State<'_, Arc<Core>>, id: i64) -> Result<ServerLive, Error> {
    core.server_live(id).await
}

/// Réglages du serveur (`server.properties`).
#[tauri::command]
pub async fn server_properties(core: State<'_, Arc<Core>>, id: i64) -> Result<ServerProperties, Error> {
    core.server_properties(id).await
}

/// Modifie un réglage existant ; effet au prochain démarrage.
#[tauri::command]
pub async fn set_server_property(
    core: State<'_, Arc<Core>>,
    id: i64,
    property: String,
    value: String,
) -> Result<(), Error> {
    core.set_server_property(id, &property, &value).await
}

/// Détail d'une MyBox (renouvellement automatique, ressources restantes, offre, serveurs).
#[tauri::command]
pub async fn mybox_details(core: State<'_, Arc<Core>>, id: i64) -> Result<MyBoxDetails, Error> {
    core.mybox_details(id).await
}

// --- Gestion des MyBox (core/src/mybox.rs) -----------------------------------

/// Capacité de toutes les MyBox : CPU/RAM totaux, alloués, restants, disque, emplacements.
#[tauri::command]
pub async fn mybox_capacities(core: State<'_, Arc<Core>>) -> Result<Vec<MyBoxCapacity>, Error> {
    core.mybox_capacities().await
}

#[tauri::command]
pub async fn mybox_capacity(core: State<'_, Arc<Core>>, id: i64) -> Result<MyBoxCapacity, Error> {
    core.mybox_capacity(id).await
}

/// Catalogue de création (jeux, champs requis, localisations), mis en cache côté Rust.
#[tauri::command]
pub async fn server_catalog(core: State<'_, Arc<Core>>) -> Result<ServerCatalog, Error> {
    core.server_catalog().await
}

#[tauri::command]
pub async fn mybox_create_server(core: State<'_, Arc<Core>>, input: CreateServerInput) -> Result<CreatedServer, Error> {
    core.mybox_create_server(input).await
}

#[tauri::command]
pub async fn mybox_resize_server(
    core: State<'_, Arc<Core>>,
    mybox_id: i64,
    server_id: i64,
    cpu: i64,
    ram: i64,
) -> Result<(), Error> {
    core.mybox_resize_server(mybox_id, server_id, cpu, ram).await
}

#[tauri::command]
pub async fn mybox_set_server_paused(
    core: State<'_, Arc<Core>>,
    mybox_id: i64,
    server_id: i64,
    paused: bool,
) -> Result<PauseOutcome, Error> {
    core.mybox_set_server_paused(mybox_id, server_id, paused).await
}

#[tauri::command]
pub async fn mybox_reorder_servers(core: State<'_, Arc<Core>>, mybox_id: i64, server_ids: Vec<i64>) -> Result<(), Error> {
    core.mybox_reorder_servers(mybox_id, server_ids).await
}

#[tauri::command]
pub async fn rename_server(core: State<'_, Arc<Core>>, server_id: i64, name: String) -> Result<(), Error> {
    core.rename_server(server_id, &name).await
}

#[tauri::command]
pub async fn rename_mybox(core: State<'_, Arc<Core>>, mybox_id: i64, name: String) -> Result<(), Error> {
    core.rename_mybox(mybox_id, &name).await
}

#[tauri::command]
pub async fn mybox_snapshot_before_delete(
    core: State<'_, Arc<Core>>,
    mybox_id: i64,
    server_id: i64,
) -> Result<SnapshotJob, Error> {
    core.mybox_snapshot_before_delete(mybox_id, server_id).await
}

/// Avancement d'un job de sauvegarde (snapshot avant suppression, reprise d'un serveur en pause).
#[tauri::command]
pub async fn backup_job(core: State<'_, Arc<Core>>, job_id: i64) -> Result<BackupJob, Error> {
    core.backup_job(job_id).await
}

/// Suppression définitive : `confirm` doit reprendre exactement le nom du serveur (vérifié en Rust).
#[tauri::command]
pub async fn mybox_delete_server(
    core: State<'_, Arc<Core>>,
    mybox_id: i64,
    server_id: i64,
    confirm: String,
) -> Result<(), Error> {
    core.mybox_delete_server(mybox_id, server_id, &confirm).await
}

/// Plan de placement (calcul pur, rien n'est modifié).
#[tauri::command]
pub async fn mybox_plan_placement(
    core: State<'_, Arc<Core>>,
    requests: Vec<PlacementRequest>,
    strategy: String,
) -> Result<PlacementPlan, Error> {
    core.mybox_plan_placement(requests, &strategy).await
}

#[tauri::command]
pub async fn live_players_bulk(
    core: State<'_, Arc<Core>>,
    ids: Vec<i64>,
) -> Result<Vec<LivePlayers>, Error> {
    core.live_players_bulk(&ids).await
}

#[tauri::command]
pub async fn list_eggs(core: State<'_, Arc<Core>>) -> Result<Vec<Egg>, Error> {
    core.list_eggs().await
}

#[tauri::command]
pub async fn server_activity(
    core: State<'_, Arc<Core>>,
    id: i64,
    limit: i64,
    offset: i64,
) -> Result<ActivityPage, Error> {
    core.server_activity(id, limit, offset).await
}

#[tauri::command]
pub async fn user_notifications(
    core: State<'_, Arc<Core>>,
) -> Result<Vec<UserNotification>, Error> {
    core.user_notifications().await
}

/// Historique croisé : surveillance locale (et du service d'arrière-plan quand c'est lui qui
/// supervise), complétée par les statistiques de l'hébergeur là où rien ne surveillait.
#[tauri::command]
pub async fn metrics_history(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    since_secs: i64,
    max_points: Option<u32>,
) -> Result<MetricsHistory, Error> {
    core.server_history(server_id, since_secs, max_points).await
}

#[tauri::command]
pub fn get_supervisor_config(core: State<'_, Arc<Core>>) -> SupervisorConfig {
    core.get_supervisor_config()
}

/// Enregistre les réglages et les transmet au service d'arrière-plan s'il supervise.
#[tauri::command]
pub async fn set_supervisor_config(
    core: State<'_, Arc<Core>>,
    config: SupervisorConfig,
) -> Result<(), Error> {
    core.set_supervisor_config_synced(config).await;
    Ok(())
}

#[tauri::command]
pub fn get_mcp_config(core: State<'_, Arc<Core>>) -> McpConfig {
    core.get_mcp_config()
}

#[tauri::command]
pub fn set_mcp_config(core: State<'_, Arc<Core>>, config: McpConfig) {
    core.set_mcp_config(config);
}

// --- Garde des agents MCP : journal, changesets, annulation (agent_guard.rs) ----------------------

/// Journal des appels d'outils reçus par le serveur MCP (y compris par un processus MCP externe).
/// Asynchrone : la lecture SQLite ne bloque pas le fil principal.
#[tauri::command]
pub async fn agent_actions(
    core: State<'_, Arc<Core>>,
    query: minestrator_core::AgentActionQuery,
) -> Result<Vec<minestrator_core::AgentAction>, Error> {
    core.agent_actions(query)
}

/// Modifications récentes des agents, regroupées par session.
#[tauri::command]
pub async fn agent_changesets(
    core: State<'_, Arc<Core>>,
    limit: u32,
) -> Result<Vec<minestrator_core::Changeset>, Error> {
    core.agent_changesets(limit)
}

/// Annule les modifications d'un changeset (confirmées par l'utilisateur dans l'UI).
#[tauri::command]
pub async fn rollback_changeset(
    core: State<'_, Arc<Core>>,
    changeset_id: String,
    steps: Option<u32>,
    force: bool,
) -> Result<minestrator_core::RollbackReport, Error> {
    core.rollback_changeset(&changeset_id, steps, force).await
}

// --- Secrets des agents (agent_secrets.rs) : écrits par référence `{{secret:NOM}}` ---------------

/// Secrets des agents enregistrés : noms, descriptions, dates — jamais les valeurs.
#[tauri::command]
pub async fn agent_secrets(
    core: State<'_, Arc<Core>>,
) -> Result<Vec<minestrator_core::AgentSecret>, Error> {
    core.agent_secrets()
}

/// Ajoute un secret saisi : la valeur part au stockage sécurisé et n'est jamais relue par l'UI.
#[tauri::command]
pub async fn add_agent_secret(
    core: State<'_, Arc<Core>>,
    name: String,
    description: String,
    value: String,
) -> Result<minestrator_core::AgentSecret, Error> {
    core.add_agent_secret(&name, &description, &value)
}

/// Crée un secret aléatoire (générateur du système), jamais affiché.
#[tauri::command]
pub async fn generate_agent_secret(
    core: State<'_, Arc<Core>>,
    name: String,
    description: String,
    length: Option<u32>,
    charset: Option<minestrator_core::SecretCharset>,
) -> Result<minestrator_core::AgentSecret, Error> {
    core.generate_agent_secret(&name, &description, length, charset)
}

/// Supprime un secret (confirmé par l'utilisateur dans l'UI).
#[tauri::command]
pub async fn delete_agent_secret(core: State<'_, Arc<Core>>, name: String) -> Result<(), Error> {
    core.delete_agent_secret(&name)
}

// --- Vue Réseau : réseaux proxy Velocity / BungeeCord (network/view.rs) --------------------------

/// Proxys d'une MyBox (`null` : tout le compte), entrées, réglages des serveurs de jeu, problèmes.
#[tauri::command]
pub async fn network_topology(
    core: State<'_, Arc<Core>>,
    mybox_id: Option<i64>,
) -> Result<minestrator_core::NetworkTopology, Error> {
    core.network_topology(mybox_id).await
}

/// Ping de serveurs du compte (Java, ou Bedrock en UDP).
#[tauri::command]
pub async fn network_ping(
    core: State<'_, Arc<Core>>,
    server_ids: Vec<i64>,
    bedrock: bool,
) -> Result<Vec<minestrator_core::NetworkPing>, Error> {
    core.network_ping(server_ids, bedrock).await
}

/// Bases de données d'une MyBox, sans mot de passe (préréglage LuckPerms).
#[tauri::command]
pub async fn network_databases(
    core: State<'_, Arc<Core>>,
    mybox_id: i64,
) -> Result<Vec<minestrator_core::NetworkDatabase>, Error> {
    core.network_databases(mybox_id).await
}

/// Liaison proxy → serveurs de jeu : simulation sans `apply`, application du plan simulé (même
/// empreinte) après confirmation dans l'UI.
#[tauri::command]
pub async fn network_link(
    core: State<'_, Arc<Core>>,
    request: minestrator_core::LinkRequest,
    apply: Option<String>,
) -> Result<minestrator_core::NetworkLinkPlan, Error> {
    core.network_link(request, apply).await
}

/// Préréglage LuckPerms ou Geyser : même déroulé ; `confirmed` couvre les effets qui ne se
/// défont pas (`to_confirm`).
#[tauri::command]
pub async fn network_preset(
    core: State<'_, Arc<Core>>,
    request: minestrator_core::NetworkPresetRequest,
    apply: Option<String>,
    confirmed: bool,
) -> Result<minestrator_core::NetworkPresetPlan, Error> {
    core.network_preset(request, apply, confirmed).await
}

#[tauri::command]
pub fn get_privacy_config(core: State<'_, Arc<Core>>) -> PrivacyConfig {
    core.get_privacy_config()
}

#[tauri::command]
pub fn set_privacy_config(core: State<'_, Arc<Core>>, config: PrivacyConfig) {
    core.set_privacy_config(config);
}

/// Chemin absolu de l'exécutable de l'app — pour composer la config MCP de Claude
/// (`<exe> --mcp`).
#[tauri::command]
pub fn app_exe_path() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Détecte les agents CLI installés (Claude Code / OpenCode / Gemini) pour l'UI Copilote.
#[tauri::command]
pub async fn detect_clis() -> Vec<CliStatus> {
    minestrator_core::detect_clis().await
}

#[tauri::command]
pub async fn console_logs(core: State<'_, Arc<Core>>, id: i64) -> Result<Vec<String>, Error> {
    core.console_logs(id).await
}

#[tauri::command]
pub async fn power_action(core: State<'_, Arc<Core>>, id: i64, action: String) -> Result<(), Error> {
    core.power_action(id, &action).await
}

#[tauri::command]
pub async fn send_command(core: State<'_, Arc<Core>>, id: i64, command: String) -> Result<(), Error> {
    core.send_command(id, &command).await
}

#[tauri::command]
pub async fn player_action(
    core: State<'_, Arc<Core>>,
    id: i64,
    action: String,
    player: String,
) -> Result<(), Error> {
    core.player_action(id, &action, &player).await
}

// --- Joueurs déjà venus (Minecraft Java) -----------------------------------

/// Joueurs déjà venus : recherche, filtre, tri, pagination et statistiques (liste complète gardée
/// une minute par le cœur ; `refresh` la relit).
#[tauri::command]
pub async fn known_players(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    query: PlayersQuery,
    refresh: bool,
) -> Result<PlayersPage, Error> {
    core.known_players(server_id, query, refresh).await
}

/// Fiche d'un joueur (statistiques, état, dates de venue).
#[tauri::command]
pub async fn player_profile(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    uuid: String,
) -> Result<PlayerProfile, Error> {
    core.player_profile(server_id, &uuid).await
}

/// Inventaire d'un joueur, en lecture seule.
#[tauri::command]
pub async fn player_inventory(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    uuid: String,
) -> Result<PlayerInventory, Error> {
    core.player_inventory(server_id, &uuid).await
}

// --- Console WebSocket ----------------------------------------------------

// async : garantit l'exécution dans le runtime tokio (le core fait `tokio::spawn`).
#[tauri::command]
pub async fn console_connect(
    core: State<'_, Arc<Core>>,
    conn_id: String,
    server_id: i64,
) -> Result<(), Error> {
    core.console_connect(conn_id, server_id)
}

#[tauri::command]
pub fn console_disconnect(core: State<'_, Arc<Core>>, conn_id: String) {
    core.console_disconnect(&conn_id);
}

// --- SFTP -----------------------------------------------------------------

#[tauri::command]
pub async fn sftp_list(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<Vec<SftpEntry>, Error> {
    core.sftp_list(server_id, &path).await
}

#[tauri::command]
pub async fn sftp_read_text(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<String, Error> {
    core.sftp_read_text(server_id, &path).await
}

#[tauri::command]
pub async fn sftp_write_text(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
    content: String,
) -> Result<(), Error> {
    core.sftp_write_text(server_id, &path, &content).await
}

#[tauri::command]
pub async fn sftp_mkdir(core: State<'_, Arc<Core>>, server_id: i64, path: String) -> Result<(), Error> {
    core.sftp_mkdir(server_id, &path).await
}

#[tauri::command]
pub async fn sftp_delete(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
    is_dir: bool,
) -> Result<(), Error> {
    core.sftp_delete(server_id, &path, is_dir).await
}

#[tauri::command]
pub async fn sftp_rename(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    from: String,
    to: String,
) -> Result<(), Error> {
    core.sftp_rename(server_id, &from, &to).await
}

// Les transferts sont lancés en TÂCHE DE FOND : la commande rend la main aussitôt et la
// progression/complétion arrive via l'event `sftp://progress` (corrélé par `transfer_id`).
#[tauri::command]
pub fn sftp_upload(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    local_path: String,
    remote_dir: String,
    transfer_id: String,
) {
    let core = core.inner().clone();
    tauri::async_runtime::spawn(async move {
        core.run_sftp_upload(server_id, &local_path, &remote_dir, &transfer_id).await;
    });
}

#[tauri::command]
pub fn sftp_download(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    remote_path: String,
    local_path: String,
    transfer_id: String,
) {
    let core = core.inner().clone();
    tauri::async_runtime::spawn(async move {
        core.run_sftp_download(server_id, &remote_path, &local_path, &transfer_id).await;
    });
}

/// Télécharge une sélection (fichiers/dossiers) en UN `.zip` local, en tâche de fond : archive
/// construite par le serveur puis rapatriée par SFTP (repli : construite par l'appareil).
#[tauri::command]
pub fn sftp_download_zip(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    paths: Vec<String>,
    local_zip: String,
    transfer_id: String,
) {
    let core = core.inner().clone();
    tauri::async_runtime::spawn(async move {
        core.run_sftp_download_zip(server_id, paths, &local_zip, &transfer_id).await;
    });
}

/// Demande l'arrêt d'un transfert ou du suivi d'une opération sur le serveur. Sans effet s'il est
/// déjà fini.
#[tauri::command]
pub fn cancel_transfer(core: State<'_, Arc<Core>>, transfer_id: String) {
    core.cancel_transfer(&transfer_id);
}

// --- Fichiers côté serveur (compression, extraction, espace disque) ------------------------

/// Compresse une sélection SUR LE SERVEUR (archive `.zip` conservée dans son dossier), en tâche de
/// fond : progression et fin via `sftp://progress` (`direction = server`, corrélé par
/// `transfer_id`). `name` absent : nom par défaut du panel.
#[tauri::command]
pub fn server_compress(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    paths: Vec<String>,
    name: Option<String>,
    transfer_id: String,
) {
    let core = core.inner().clone();
    tauri::async_runtime::spawn(async move {
        let _ = core.server_compress(server_id, paths, name, &transfer_id).await;
    });
}

/// Extrait une archive du serveur dans `dest_dir`, par le serveur (repli : par l'appareil). Suivie
/// dans les transferts ; rend la main une fois l'extraction finie.
#[tauri::command]
pub async fn server_extract(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
    dest_dir: String,
    transfer_id: String,
) -> Result<ExtractOutcome, Error> {
    core.run_extract_archive(server_id, &path, &dest_dir, &transfer_id).await
}

/// Ce qui occupe le plus de place dans un dossier (tailles récursives calculées par le serveur).
#[tauri::command]
pub async fn disk_usage(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
    limit: Option<u32>,
) -> Result<DiskUsage, Error> {
    core.disk_usage(server_id, &path, limit.unwrap_or(0)).await
}

/// Occupation du disque face à la limite du serveur et à celle de sa MyBox.
#[tauri::command]
pub async fn disk_space(core: State<'_, Arc<Core>>, server_id: i64) -> Result<DiskSpace, Error> {
    core.disk_space(server_id).await
}

#[tauri::command]
pub async fn sftp_archive_list(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<Vec<ArchiveEntry>, Error> {
    core.sftp_archive_list(server_id, &path).await
}

#[tauri::command]
pub async fn sftp_archive_read_text(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
    entry: String,
) -> Result<String, Error> {
    core.sftp_archive_read_text(server_id, &path, &entry).await
}

#[tauri::command]
pub async fn sftp_gz_text(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<String, Error> {
    core.sftp_gz_text(server_id, &path).await
}

/// Aperçu image : renvoie le fichier distant en data-URI base64 (`data:image/...`).
#[tauri::command]
pub async fn sftp_read_data_uri(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<String, Error> {
    core.sftp_read_data_uri(server_id, &path).await
}

/// Décode un fichier NBT distant (`.dat`, `level.dat`, playerdata…) en arbre typé.
#[tauri::command]
pub async fn sftp_nbt_tree(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<NbtNode, Error> {
    core.sftp_nbt_tree(server_id, &path).await
}

/// Inspection lecture seule d'une région `.mca` (chunks générés / corrompus).
#[tauri::command]
pub async fn sftp_inspect_region(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<String, Error> {
    core.sftp_inspect_region(server_id, &path).await
}

/// Liste les chunks générés d'une région `.mca`.
#[tauri::command]
pub async fn sftp_region_chunks(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<Vec<RegionChunk>, Error> {
    core.sftp_region_chunks(server_id, &path).await
}

/// Arbre NBT typé d'un chunk d'une région `.mca` (coordonnées de chunk globales).
#[tauri::command]
pub async fn sftp_region_chunk_tree(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
    x: i64,
    z: i64,
) -> Result<NbtNode, Error> {
    core.sftp_region_chunk_tree(server_id, &path, x, z).await
}

/// SNBT (`/data`) d'un fichier NBT distant.
#[tauri::command]
pub async fn sftp_nbt_snbt(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
) -> Result<String, Error> {
    core.sftp_nbt_snbt(server_id, &path).await
}

/// SNBT (`/data`) d'un chunk d'une région `.mca`.
#[tauri::command]
pub async fn sftp_region_chunk_snbt(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
    x: i64,
    z: i64,
) -> Result<String, Error> {
    core.sftp_region_chunk_snbt(server_id, &path, x, z).await
}

/// Exporte un texte (log console, fichier) vers un service de paste public (contenu anonymisé).
#[tauri::command]
pub async fn paste_upload(
    core: State<'_, Arc<Core>>,
    service: String,
    content: String,
) -> Result<String, Error> {
    core.paste_upload(&service, &content).await
}

/// Réduit l'application dans le tray (elle continue en tâche de fond).
#[tauri::command]
pub fn hide_to_tray(window: tauri::Window) {
    let _ = window.hide();
}

/// Quitte complètement l'application.
#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

// --- Journaux (rapport de bug) ----------------------------------------------

/// Journaux récents **anonymisés**, à joindre à un rapport de bug (le front les copie).
#[tauri::command]
pub fn export_logs() -> String {
    minestrator_core::logs::export_recent(minestrator_core::logs::EXPORT_MAX_BYTES)
}

/// Ouvre le dossier des journaux dans le gestionnaire de fichiers. Erreur locale (chaîne) : rien
/// à voir avec l'API, donc pas de variant de `core::Error`.
#[tauri::command]
pub fn open_logs_dir(app: tauri::AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = minestrator_core::logs::logs_dir()
        .ok_or_else(|| "dossier des journaux introuvable".to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("dossier des journaux : {e}"))?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn sftp_extract_entry(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    path: String,
    entry: String,
    local_path: String,
) -> Result<(), Error> {
    core.sftp_extract_entry(server_id, &path, &entry, &local_path).await
}

#[tauri::command]
pub fn sftp_disconnect(core: State<'_, Arc<Core>>, server_id: i64) {
    core.sftp_disconnect(server_id);
}

// --- Mot de passe SFTP de secours (saisi par serveur quand celui de l'API manque) ---------

/// Vérifie le mot de passe en ouvrant une session, puis l'enregistre dans le stockage sécurisé.
/// Refusé par le serveur → erreur `sftp_auth`, rien n'est enregistré.
#[tauri::command]
pub async fn sftp_set_password(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    password: String,
) -> Result<(), Error> {
    core.set_sftp_password(server_id, &password).await
}

#[tauri::command]
pub fn sftp_forget_password(core: State<'_, Arc<Core>>, server_id: i64) -> Result<(), Error> {
    core.forget_sftp_password(server_id)
}

#[tauri::command]
pub fn sftp_has_password(core: State<'_, Arc<Core>>, server_id: i64) -> bool {
    core.has_sftp_password(server_id)
}

/// Régénère le mot de passe SFTP du compte (le même pour tous ses serveurs) et le renvoie, pour
/// que l'utilisateur mette à jour ses autres clients SFTP.
#[tauri::command]
pub async fn regenerate_sftp_password(core: State<'_, Arc<Core>>, server_id: i64) -> Result<String, Error> {
    core.regenerate_sftp_password(server_id).await
}

/// Identité du serveur SFTP (empreinte mémorisée, et celle présentée lors d'un refus).
#[tauri::command]
pub async fn sftp_host_key(core: State<'_, Arc<Core>>, server_id: i64) -> Result<SftpHostKey, Error> {
    core.sftp_host_key(server_id).await
}

/// Accepte la nouvelle empreinte présentée par le serveur SFTP (après confirmation explicite).
#[tauri::command]
pub async fn sftp_trust_host_key(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    fingerprint: String,
) -> Result<(), Error> {
    core.trust_sftp_host_key(server_id, &fingerprint).await
}

// --- Copilote (agent LLM multi-fournisseur) -------------------------------

#[tauri::command]
pub fn get_copilot_config(core: State<'_, Arc<Core>>) -> CopilotConfig {
    core.get_copilot_config()
}

#[tauri::command]
pub fn set_copilot_config(core: State<'_, Arc<Core>>, config: CopilotConfig) {
    core.set_copilot_config(config);
}

/// Une clé LLM est-elle enregistrée pour le fournisseur sélectionné ?
#[tauri::command]
pub fn has_copilot_key(core: State<'_, Arc<Core>>) -> Result<bool, Error> {
    core.has_copilot_key()
}

/// Enregistre la clé LLM du fournisseur sélectionné (trousseau OS).
#[tauri::command]
pub fn set_copilot_key(core: State<'_, Arc<Core>>, key: String) -> Result<(), Error> {
    core.set_copilot_key(&key)
}

#[tauri::command]
pub fn clear_copilot_key(core: State<'_, Arc<Core>>) -> Result<(), Error> {
    core.clear_copilot_key()
}

/// Applique une action proposée par le Copilote (bouton « Appliquer »).
#[tauri::command]
pub async fn copilot_apply(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    tool: String,
    args: Value,
) -> Result<String, Error> {
    core.copilot_apply(server_id, &tool, args).await
}

/// Déclenche un diagnostic manuel (async : garantit le contexte runtime tokio).
#[tauri::command]
pub async fn copilot_diagnose_now(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    server_name: String,
) -> Result<(), Error> {
    core.inner().clone().diagnose_now(server_id, server_name);
    Ok(())
}

/// Analyse un extrait sélectionné (clic droit → Copilote).
#[tauri::command]
pub async fn copilot_analyze(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    server_name: String,
    text: String,
) -> Result<(), Error> {
    core.inner()
        .clone()
        .copilot_analyze(server_id, server_name, text);
    Ok(())
}

/// Analyse de performance Spark (bouton « Analyser les performances »).
#[tauri::command]
pub async fn copilot_performance(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    server_name: String,
) -> Result<(), Error> {
    core.inner().clone().analyze_performance(server_id, server_name);
    Ok(())
}

/// Assistant conversationnel : envoie un message et renvoie la réponse (+ actions proposées).
#[tauri::command]
pub async fn chat_send(
    core: State<'_, Arc<Core>>,
    session_id: String,
    server_id: i64,
    server_name: String,
    message: String,
    autonomous: bool,
) -> Result<ChatReply, Error> {
    Ok(core
        .chat_send(session_id, server_id, server_name, message, autonomous)
        .await)
}

/// Réinitialise une conversation assistant.
#[tauri::command]
pub fn chat_reset(core: State<'_, Arc<Core>>, session_id: String) {
    core.chat_reset(&session_id);
}

/// Pré-chauffe (F) : démarre en arrière-plan le process agent persistant d'une session, avant le
/// 1er message, pour masquer le bootstrap. Best-effort — n'échoue jamais côté UI.
#[tauri::command]
pub async fn chat_warm(
    core: State<'_, Arc<Core>>,
    session_id: String,
    server_id: i64,
    autonomous: bool,
) -> Result<(), Error> {
    core.chat_warm(session_id, server_id, autonomous).await;
    Ok(())
}

// --- Filet de sécurité : backups & snapshots ------------------------------

#[tauri::command]
pub async fn list_backups(core: State<'_, Arc<Core>>, server_id: i64) -> Result<Vec<Backup>, Error> {
    core.list_backups(server_id).await
}

#[tauri::command]
pub async fn list_snapshots(core: State<'_, Arc<Core>>) -> Result<Vec<Snapshot>, Error> {
    core.list_snapshots().await
}

#[tauri::command]
pub async fn create_snapshot(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    name: String,
) -> Result<i64, Error> {
    core.create_snapshot(server_id, &name).await
}

/// DESTRUCTIF : écrase le serveur avec l'état du snapshot. `keep_excluded` : garde les fichiers
/// que les sauvegardes excluent (journaux, verrous…).
#[tauri::command]
pub async fn restore_snapshot(
    core: State<'_, Arc<Core>>,
    snapshot_id: i64,
    server_id: i64,
    keep_excluded: bool,
) -> Result<i64, Error> {
    core.restore_snapshot(snapshot_id, server_id, keep_excluded).await
}

/// DESTRUCTIF : écrase le serveur avec l'état du backup quotidien.
#[tauri::command]
pub async fn restore_backup(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    backup_id: i64,
    keep_excluded: bool,
) -> Result<(), Error> {
    core.restore_backup(server_id, backup_id, keep_excluded).await
}

/// Lien signé (24 h) de téléchargement d'un backup quotidien. Jeton porteur : le front l'ouvre
/// dans le navigateur sans l'afficher.
#[tauri::command]
pub async fn backup_download_link(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    backup_id: i64,
) -> Result<String, Error> {
    core.backup_download_link(server_id, backup_id).await
}

/// Lien signé (24 h) de téléchargement d'un snapshot (offre payante active requise).
#[tauri::command]
pub async fn snapshot_download_link(core: State<'_, Arc<Core>>, snapshot_id: i64) -> Result<String, Error> {
    core.snapshot_download_link(snapshot_id).await
}

#[tauri::command]
pub async fn delete_snapshot(core: State<'_, Arc<Core>>, snapshot_id: i64) -> Result<i64, Error> {
    core.delete_snapshot(snapshot_id).await
}

// --- Marketplace (mods & plugins) -----------------------------------------

#[tauri::command]
pub async fn market_minecraft_versions(core: State<'_, Arc<Core>>) -> Result<Vec<String>, Error> {
    core.market_minecraft_versions().await
}

#[tauri::command]
pub async fn market_list(
    core: State<'_, Arc<Core>>,
    kind: String,
    source: String,
    page: i64,
    query: String,
    loader: String,
    game_version: String,
) -> Result<MarketPage, Error> {
    core.market_list(&kind, &source, page, &query, &loader, &game_version).await
}

#[tauri::command]
pub async fn market_versions(
    core: State<'_, Arc<Core>>,
    source: String,
    slug_or_id: String,
    loader: String,
    game_version: String,
) -> Result<Vec<MarketVersion>, Error> {
    core.market_versions(&source, &slug_or_id, &loader, &game_version).await
}

#[tauri::command]
pub async fn install_mod(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    source: String,
    kind: String,
    slug: String,
    version_id: String,
    loader: String,
) -> Result<(), Error> {
    core.install_mod(server_id, &source, &kind, &slug, &version_id, &loader).await
}

#[tauri::command]
pub async fn installed_mods(
    core: State<'_, Arc<Core>>,
    server_id: i64,
) -> Result<Vec<InstalledItem>, Error> {
    core.installed_mods(server_id).await
}

#[tauri::command]
pub async fn installed_plugins(
    core: State<'_, Arc<Core>>,
    server_id: i64,
) -> Result<Vec<InstalledItem>, Error> {
    core.installed_plugins(server_id).await
}

#[tauri::command]
pub async fn installed_datapacks(
    core: State<'_, Arc<Core>>,
    server_id: i64,
) -> Result<Vec<InstalledItem>, Error> {
    core.installed_datapacks(server_id).await
}

/// Mises à jour disponibles des mods, plugins et datapacks (gardées 15 min, `force` revérifie).
#[tauri::command]
pub async fn content_updates(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    force: bool,
) -> Result<ContentUpdates, Error> {
    core.content_updates(server_id, force).await
}

/// Applique des mises à jour (nouvelle version installée, ancien fichier supprimé).
#[tauri::command]
pub async fn apply_content_updates(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    items: Vec<UpdateSelection>,
) -> Result<UpdateReport, Error> {
    core.apply_content_updates(server_id, items).await
}

// --- Mods Satisfactory (ficsit.app) ---------------------------------------

#[tauri::command]
pub async fn ficsit_search(
    core: State<'_, Arc<Core>>,
    search: String,
    offset: i64,
    limit: i64,
    order_by: String,
    order: String,
) -> Result<FicsitModPage, Error> {
    core.ficsit_search(&search, offset, limit, &order_by, &order).await
}

#[tauri::command]
pub async fn ficsit_mod_versions(
    core: State<'_, Arc<Core>>,
    mod_id: String,
) -> Result<Vec<FicsitVersion>, Error> {
    core.ficsit_mod_versions(&mod_id).await
}

#[tauri::command]
pub async fn ficsit_sml_versions(core: State<'_, Arc<Core>>) -> Result<Vec<SmlVersion>, Error> {
    core.ficsit_sml_versions().await
}

// --- Marketplaces de mods multi-sources (Thunderstore / Factorio / uMod) ---

#[tauri::command]
pub async fn mods_search(
    core: State<'_, Arc<Core>>,
    source: String,
    family: String,
    query: String,
    order: String,
    page: i64,
) -> Result<MarketModPage, Error> {
    core.mods_search(&source, &family, &query, &order, page).await
}

#[tauri::command]
pub async fn mods_versions(
    core: State<'_, Arc<Core>>,
    source: String,
    reference: String,
) -> Result<Vec<MarketModVersion>, Error> {
    core.mods_versions(&source, &reference).await
}

/// Installe un OU plusieurs mods (fond, un seul redémarrage) : suivi via l'event
/// `mods://install-progress` (corrélé par `transferId`).
#[tauri::command]
pub fn mods_install(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    source: String,
    items: Vec<ModInstallItem>,
    transfer_id: String,
) {
    let core = core.inner().clone();
    let items: Vec<(String, String)> =
        items.into_iter().map(|i| (i.reference, i.version)).collect();
    tauri::async_runtime::spawn(async move {
        core.run_mods_install(server_id, source, items, transfer_id).await;
    });
}

#[tauri::command]
pub async fn mods_installed(
    core: State<'_, Arc<Core>>,
    source: String,
    server_id: i64,
) -> Result<Vec<MarketInstalledMod>, Error> {
    core.mods_installed(&source, server_id).await
}

#[tauri::command]
pub async fn mods_set_enabled(
    core: State<'_, Arc<Core>>,
    source: String,
    server_id: i64,
    reference: String,
    enabled: bool,
) -> Result<(), Error> {
    core.mods_set_enabled(&source, server_id, &reference, enabled).await
}

#[tauri::command]
pub async fn mods_remove(
    core: State<'_, Arc<Core>>,
    source: String,
    server_id: i64,
    reference: String,
) -> Result<(), Error> {
    core.mods_remove(&source, server_id, &reference).await
}

// --- Réglages par jeu (Paramètres → Jeux) ---------------------------------

#[tauri::command]
pub fn get_game_settings(core: State<'_, Arc<Core>>) -> Result<GameSettings, Error> {
    Ok(core.get_game_settings())
}

#[tauri::command]
pub fn set_game_settings(core: State<'_, Arc<Core>>, settings: GameSettings) -> Result<(), Error> {
    core.set_game_settings(settings);
    Ok(())
}

#[tauri::command]
pub fn set_factorio_token(core: State<'_, Arc<Core>>, token: String) -> Result<(), Error> {
    core.set_factorio_token(&token)
}

#[tauri::command]
pub fn has_factorio_token(core: State<'_, Arc<Core>>) -> Result<bool, Error> {
    core.has_factorio_token()
}

#[tauri::command]
pub fn clear_factorio_token(core: State<'_, Arc<Core>>) -> Result<(), Error> {
    core.clear_factorio_token()
}

/// Mods Satisfactory installés sur le serveur (via listing SFTP du dossier `Mods/`).
#[tauri::command]
pub async fn ficsit_installed(
    core: State<'_, Arc<Core>>,
    server_id: i64,
) -> Result<Vec<FicsitInstalledMod>, Error> {
    core.ficsit_installed(server_id).await
}

#[tauri::command]
pub async fn ficsit_set_enabled(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    reference: String,
    enabled: bool,
) -> Result<(), Error> {
    core.ficsit_set_enabled(server_id, &reference, enabled).await
}

#[tauri::command]
pub async fn ficsit_remove(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    reference: String,
) -> Result<(), Error> {
    core.ficsit_remove(server_id, &reference).await
}

/// Installe un OU plusieurs mods en un lot (fond, un seul redémarrage) : suivi via l'event
/// `mods://install-progress` (corrélé par `transferId`).
#[tauri::command]
pub fn ficsit_install(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    items: Vec<FicsitInstallItem>,
    transfer_id: String,
) {
    let core = core.inner().clone();
    let items: Vec<(String, String)> =
        items.into_iter().map(|i| (i.reference, i.version_id)).collect();
    tauri::async_runtime::spawn(async move {
        core.run_ficsit_install(server_id, items, transfer_id).await;
    });
}

// --- Service d'arrière-plan (voir docs/SERVICE.md) --------------------------------------
// L'app ne parle au service que par le core (IPC local) ; les actions qui exigent des droits
// administrateur passent par une élévation du système (UAC, pkexec, osascript).

/// État du service (OS + IPC) et qui supervise. Aucune action, aucun privilège.
#[tauri::command]
pub async fn service_overview(
    core: State<'_, Arc<Core>>,
) -> Result<minestrator_core::ServiceOverview, Error> {
    Ok(core.service_overview().await)
}

/// Active le service pour l'utilisateur courant (élévation si besoin, puis clé par IPC).
#[tauri::command]
pub async fn service_enable(
    core: State<'_, Arc<Core>>,
) -> Result<minestrator_core::ServiceOverview, Error> {
    core.service_enable().await
}

/// Le service oublie la clé et cesse de superviser ; l'app reprend la main.
#[tauri::command]
pub async fn service_disable(
    core: State<'_, Arc<Core>>,
) -> Result<minestrator_core::ServiceOverview, Error> {
    core.service_disable().await
}

/// Met à jour le service (élévation) : sa copie protégée ne suit pas les mises à jour de l'app.
#[tauri::command]
pub async fn service_update(
    core: State<'_, Arc<Core>>,
) -> Result<minestrator_core::ServiceOverview, Error> {
    core.service_update().await
}

/// Choix « supervision en arrière-plan » fait dans l'installeur Windows, consommé une fois.
#[tauri::command]
pub fn service_take_pending_setup(core: State<'_, Arc<Core>>) -> bool {
    core.service_take_pending_setup()
}

/// Désinstalle le service (élévation) ; `purge` efface aussi son historique et ses journaux.
#[tauri::command]
pub async fn service_uninstall(
    core: State<'_, Arc<Core>>,
    purge: bool,
) -> Result<minestrator_core::ServiceOverview, Error> {
    core.service_uninstall(purge).await
}

/// Redémarre le service via son gestionnaire (propriétaire autorisé, sans élévation).
#[tauri::command]
pub async fn service_restart(core: State<'_, Arc<Core>>) -> Result<(), Error> {
    core.service_restart().await
}

/// Alertes récentes du service (arriéré pour le centre d'alertes, sans notification).
#[tauri::command]
pub async fn service_alerts(
    core: State<'_, Arc<Core>>,
    since_secs: i64,
) -> Result<Vec<minestrator_core::Alert>, Error> {
    core.service_alerts(since_secs).await
}

// --- Automatisations, disponibilité, alertes externes -----------------------------------
// Exécutées par le superviseur actif (l'app ou le service d'arrière-plan) : l'UI ne fait que les
// configurer et les consulter. Voir `crates/minestrator-core/src/automation.rs`.

/// Redémarrage automatique et tâches planifiées d'un serveur (compte courant).
#[tauri::command]
pub async fn server_automations(
    core: State<'_, Arc<Core>>,
    server_id: i64,
) -> Result<minestrator_core::ServerAutomations, Error> {
    core.server_automations(server_id).await
}

/// Active ou règle le redémarrage automatique après crash d'un serveur.
#[tauri::command]
pub async fn set_auto_restart(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    enabled: bool,
    max_per_hour: u32,
) -> Result<minestrator_core::RestartRule, Error> {
    core.set_auto_restart(server_id, enabled, max_per_hour).await
}

/// Crée (`id` vide) ou modifie une tâche planifiée.
#[tauri::command]
pub async fn save_scheduled_task(
    core: State<'_, Arc<Core>>,
    task: minestrator_core::ScheduledTask,
) -> Result<minestrator_core::TaskInfo, Error> {
    core.save_scheduled_task(task).await
}

#[tauri::command]
pub async fn delete_scheduled_task(core: State<'_, Arc<Core>>, task_id: String) -> Result<(), Error> {
    core.delete_scheduled_task(&task_id).await
}

/// Journal des exécutions d'un serveur (local + service d'arrière-plan), récents d'abord.
#[tauri::command]
pub async fn automation_runs(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    limit: u32,
) -> Result<Vec<minestrator_core::AutomationRun>, Error> {
    core.automation_runs(server_id, limit).await
}

/// Disponibilité 24 h / 7 j / 30 j et coupures d'un serveur.
#[tauri::command]
pub async fn uptime_report(
    core: State<'_, Arc<Core>>,
    server_id: i64,
) -> Result<minestrator_core::UptimeReport, Error> {
    core.uptime_report(server_id).await
}

/// Destinations d'alertes (jamais leurs URL, seulement leur présence).
#[tauri::command]
pub async fn list_webhooks(
    core: State<'_, Arc<Core>>,
) -> Result<Vec<minestrator_core::WebhookInfo>, Error> {
    Ok(core.webhooks())
}

/// Crée ou modifie une destination ; `url` (secret) va au stockage sécurisé.
#[tauri::command]
pub async fn save_webhook(
    core: State<'_, Arc<Core>>,
    destination: minestrator_core::WebhookDestination,
    url: Option<String>,
) -> Result<minestrator_core::WebhookInfo, Error> {
    core.save_webhook(destination, url).await
}

#[tauri::command]
pub async fn delete_webhook(core: State<'_, Arc<Core>>, id: String) -> Result<(), Error> {
    core.delete_webhook(&id).await
}

/// Message de test vers l'URL saisie, ou celle enregistrée pour `id`.
#[tauri::command]
pub async fn test_webhook(
    core: State<'_, Arc<Core>>,
    kind: minestrator_core::WebhookKind,
    url: Option<String>,
    id: Option<String>,
) -> Result<(), Error> {
    core.test_webhook(kind, url, id).await
}

// --- Tâches planifiées du panel MineStrator (exécutées par l'hébergeur) ---------------------

#[tauri::command]
pub async fn panel_schedules(core: State<'_, Arc<Core>>, server_id: i64) -> Result<Vec<PanelSchedule>, Error> {
    core.panel_schedules(server_id).await
}

#[tauri::command]
pub async fn panel_schedule_create(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    input: PanelScheduleInput,
) -> Result<(), Error> {
    core.create_panel_schedule(server_id, input).await
}

#[tauri::command]
pub async fn panel_schedule_update(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    schedule_id: i64,
    input: PanelScheduleInput,
) -> Result<(), Error> {
    core.update_panel_schedule(server_id, schedule_id, input).await
}

#[tauri::command]
pub async fn panel_schedule_delete(core: State<'_, Arc<Core>>, server_id: i64, schedule_id: i64) -> Result<(), Error> {
    core.delete_panel_schedule(server_id, schedule_id).await
}

#[tauri::command]
pub async fn panel_task_add(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    schedule_id: i64,
    input: PanelTaskInput,
) -> Result<(), Error> {
    core.add_panel_task(server_id, schedule_id, input).await
}

#[tauri::command]
pub async fn panel_task_update(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    schedule_id: i64,
    task_id: i64,
    input: PanelTaskInput,
) -> Result<(), Error> {
    core.update_panel_task(server_id, schedule_id, task_id, input).await
}

#[tauri::command]
pub async fn panel_task_delete(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    schedule_id: i64,
    task_id: i64,
) -> Result<(), Error> {
    core.delete_panel_task(server_id, schedule_id, task_id).await
}

#[tauri::command]
pub async fn panel_tasks_reorder(
    core: State<'_, Arc<Core>>,
    server_id: i64,
    schedule_id: i64,
    task_ids: Vec<i64>,
) -> Result<(), Error> {
    core.reorder_panel_tasks(server_id, schedule_id, task_ids).await
}

// --- Version portable -------------------------------------------------------

/// Fichier posé à côté de l'exécutable dans l'archive portable Windows (`release.yml`).
pub const PORTABLE_MARKER: &str = "portable.txt";

/// L'app tourne-t-elle depuis l'archive portable (aucun installeur) ? Elle ne doit alors pas
/// lancer l'installeur d'une mise à jour : l'UI renvoie vers la page de téléchargement.
#[tauri::command]
pub fn is_portable() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(PORTABLE_MARKER).is_file()))
        .unwrap_or(false)
}
