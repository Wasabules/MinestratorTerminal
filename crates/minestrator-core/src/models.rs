//! Structures (dé)sérialisées échangées avec l'API et exposées aux frontends.
//!
//! Enveloppe commune : `{ api: { code, endpoint, data, error } }` — capturée en
//! `serde_json::Value` puis désérialisée vers le type attendu (pas de bornes génériques).

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Envelope {
    pub api: ApiBody,
}

#[derive(Debug, Deserialize)]
pub struct ApiBody {
    #[allow(dead_code)]
    #[serde(default)]
    pub code: Option<i64>,
    #[allow(dead_code)]
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub data: Option<serde_json::Value>,
}

// --- GET /user ------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct UserData {
    pub user: UserWrap,
}

#[derive(Debug, Deserialize)]
pub struct UserWrap {
    pub datas: UserDatas,
    /// Notifications de l'hébergeur (incidents, crédits, changements d'offre…). Elles arrivent
    /// avec le profil : aucun endpoint dédié n'est accessible avec une clé du panel.
    #[serde(default)]
    pub notifications: Vec<UserNotificationRaw>,
}
// `GET /user` porte aussi `global_message`/`global_alert` (bandeaux promo de l'hébergeur) :
// volontairement non parsés — DESIGN.md §7 rappelle que ce sont des campagnes temporaires et
// qu'il ne faut pas les câbler. À reprendre le jour où l'on décide d'afficher ces bandeaux.

/// Notification brute. L'API sérialise **tout en chaînes**, y compris `id`, `viewed` et `readed`
/// (`"0"`/`"1"`) : on passe par `Value` pour accepter aussi bien `"0"` que `0`.
#[derive(Debug, Deserialize)]
pub struct UserNotificationRaw {
    #[serde(default)]
    pub id: serde_json::Value,
    #[serde(default, rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub readed: serde_json::Value,
}

/// Notification exposée aux frontends.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct UserNotification {
    pub id: String,
    /// Catégorie donnée par l'hébergeur (`Information`, `Erreur`, `StratorAI`…).
    pub kind: String,
    /// Sévérité au vocabulaire du panel : `error` | `warning` | `success` | `primary`.
    pub color: String,
    pub message: String,
    pub date: String,
    pub read: bool,
}

impl From<UserNotificationRaw> for UserNotification {
    fn from(n: UserNotificationRaw) -> Self {
        UserNotification {
            id: flat_string(&n.id),
            kind: n.kind,
            color: n.color,
            message: n.message,
            date: n.date,
            read: truthy(&n.readed),
        }
    }
}

/// Rend une valeur JSON scalaire en texte, qu'elle soit chaîne ou nombre.
fn flat_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// Vrai pour `1`, `"1"`, `true` — l'API mélange les trois selon les champs.
fn truthy(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
        serde_json::Value::String(s) => s != "0" && !s.is_empty(),
        _ => false,
    }
}

#[derive(Debug, Deserialize)]
pub struct UserDatas {
    pub id: i64,
    pub pseudo: String,
    pub mail: String,
    #[serde(default)]
    pub money: f64,
    #[serde(default)]
    pub active_mybox_count: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct UserProfile {
    pub id: i64,
    pub pseudo: String,
    pub mail: String,
    pub credits: f64,
    pub mybox_count: i64,
}

impl From<UserDatas> for UserProfile {
    fn from(d: UserDatas) -> Self {
        UserProfile {
            id: d.id,
            pseudo: d.pseudo,
            mail: d.mail,
            credits: d.money,
            mybox_count: d.active_mybox_count.unwrap_or(0),
        }
    }
}

// --- GET /user/{id}/servers ----------------------------------------------

#[derive(Debug, Deserialize)]
pub struct ServersData {
    #[serde(default)]
    servers_groups: std::collections::HashMap<String, MyBoxGroupRaw>,
    #[serde(default)]
    servers: Vec<ServerRaw>,
}

#[derive(Debug, Deserialize)]
struct MyBoxGroupRaw {
    id: i64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    owner: i64,
    #[serde(default)]
    offer: String,
    #[serde(default)]
    resources: ResourcesRaw,
    #[serde(default)]
    tend_days: i64,
    #[serde(default)]
    is_expired: i64,
    #[serde(default)]
    is_suspended: i64,
    #[serde(default)]
    is_pro: i64,
    /// Offre d'essai (période limitée) — distincte de `is_free`.
    #[serde(default)]
    is_trial: i64,
    /// Ressources bonus offertes sur la MyBox (promo, parrainage…).
    #[serde(default)]
    has_bonus: i64,
    /// Date d'expiration (`YYYY-MM-DD HH:MM:SS`) — `tend_days` n'en donne que le nombre de jours.
    #[serde(default)]
    tend: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct ResourcesRaw {
    #[serde(default)]
    cpu: i64,
    #[serde(default)]
    ram: i64,
    #[serde(default)]
    disk: i64,
}

#[derive(Debug, Deserialize)]
struct ServerRaw {
    id: i64,
    #[serde(default)]
    name: String,
    id_mybox: i64,
    #[serde(default)]
    egg_name: String,
    #[serde(default)]
    egg_icon: Option<String>,
    #[serde(default)]
    ip: String,
    #[serde(default)]
    port: i64,
    #[serde(default)]
    dns: Option<String>,
    #[serde(default)]
    hibernation: i64,
    #[serde(default)]
    is_disabled: i64,
    #[serde(default)]
    is_suspended: i64,
    #[serde(default)]
    is_expired: i64,
    #[serde(default)]
    is_bedrock: i64,
    #[serde(default)]
    owner: i64,
    /// Identifiant d'egg **exact** (catalogue `/site/eggs`) : bien plus fiable que `egg_name`
    /// pour reconnaître le jeu. Voir [`crate::games`].
    #[serde(default)]
    id_egg: Option<i64>,
    /// Malgré son nom, ce n'est pas une date mais l'**URL signée de téléchargement** du dernier
    /// backup (`https://flash.minestrator.com/get/<jeton chiffré>`, vérifié le 2026-08-19).
    /// Jeton porteur : ne pas l'afficher en clair ni le journaliser.
    #[serde(default)]
    last_backup: Option<String>,
    /// Avertissements configurés par l'hébergeur, à afficher AVANT l'action correspondante
    /// (chaîne vide = rien à afficher).
    #[serde(default)]
    poweraction_message_restart: Option<String>,
    #[serde(default)]
    poweraction_message_stop: Option<String>,
    /// Malgré son nom, ce champ ne porte pas une note libre mais une **clé de traduction du
    /// panel** expliquant l'indisponibilité (vérifié le 2026-08-19 : tous les serveurs suspendus
    /// du compte de test renvoient `PANEL.SERVERS_LIST.SERVER_IS_DISABLED_MYBOX`, les actifs
    /// `null` ou `""`). À traduire côté frontend, jamais à afficher brut.
    #[serde(default)]
    note: Option<String>,
    /// Fin d'abonnement du serveur (`YYYY-MM-DD HH:MM:SS`).
    #[serde(default)]
    tend: Option<String>,
    /// Référence courte à donner au support (ex. `P75E4`).
    #[serde(default)]
    hashsupport: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ServersOverview {
    pub myboxes: Vec<MyBoxSummary>,
    pub servers: Vec<ServerListItem>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MyBoxSummary {
    pub id: i64,
    pub name: String,
    pub offer: String,
    pub owner: bool,
    pub cpu: i64,
    pub ram: i64,
    pub disk: i64,
    pub days_left: i64,
    pub expired: bool,
    pub suspended: bool,
    pub pro: bool,
    pub trial: bool,
    pub bonus: bool,
    /// Date d'expiration brute, pour un affichage exact (`days_left` reste l'arrondi).
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ServerListItem {
    pub id: i64,
    pub name: String,
    pub mybox_id: i64,
    pub egg_name: String,
    /// Nom de fichier brut renvoyé par l'API (`minecraft.webp`) — conservé pour le debug.
    pub egg_icon: Option<String>,
    /// URL CDN complète de la vignette du jeu, prête à poser dans un `<img>`.
    pub egg_icon_url: Option<String>,
    /// URL CDN de la bannière large du jeu (~200 Kio : ne la charger que si elle est affichée).
    pub egg_header_url: Option<String>,
    pub address: String,
    pub status: String,
    pub owner: bool,
    pub bedrock: bool,
    /// Identifiant d'egg exact (catalogue `/site/eggs`), quand l'API le fournit.
    pub egg_id: Option<i64>,
    /// URL signée de téléchargement du dernier backup automatique (`None` si aucun).
    pub last_backup_url: Option<String>,
    /// Avertissement à afficher avant un redémarrage (`None` si l'hébergeur n'en a pas défini).
    pub restart_warning: Option<String>,
    /// Avertissement à afficher avant un arrêt.
    pub stop_warning: Option<String>,
    /// Raison d'indisponibilité, sous forme de **clé i18n du panel**
    /// (`PANEL.SERVERS_LIST.SERVER_IS_DISABLED_MYBOX`). Vide pour un serveur sain.
    pub unavailable_reason: Option<String>,
    /// Fin d'abonnement du serveur.
    pub expires_at: Option<String>,
    /// Référence courte à donner au support.
    pub support_ref: Option<String>,
    /// Capacités dérivées du jeu (quelles vues/fonctions exposer). Voir [`crate::games`].
    pub capabilities: crate::games::GameCapabilities,
}

impl From<ServersData> for ServersOverview {
    fn from(raw: ServersData) -> Self {
        let mut myboxes: Vec<MyBoxSummary> = raw
            .servers_groups
            .into_values()
            .map(|m| MyBoxSummary {
                id: m.id,
                name: m.name,
                offer: m.offer,
                owner: m.owner != 0,
                cpu: m.resources.cpu,
                ram: m.resources.ram,
                disk: m.resources.disk,
                days_left: m.tend_days,
                expired: m.is_expired != 0,
                suspended: m.is_suspended != 0,
                pro: m.is_pro != 0,
                trial: m.is_trial != 0,
                bonus: m.has_bonus != 0,
                expires_at: m.tend,
            })
            .collect();
        myboxes.sort_by_cached_key(|m| m.name.to_lowercase());

        let mut servers: Vec<ServerListItem> = raw
            .servers
            .into_iter()
            .map(|s| ServerListItem {
                status: server_status(&s).to_string(),
                address: server_address(&s),
                capabilities: crate::games::capabilities_for_egg(
                    s.id_egg,
                    &s.egg_name,
                    s.is_bedrock != 0,
                ),
                egg_icon_url: egg_asset_url(s.egg_icon.as_deref(), crate::config::EGG_ICON_BASE),
                egg_header_url: egg_asset_url(
                    s.egg_icon.as_deref(),
                    crate::config::EGG_HEADER_BASE,
                ),
                id: s.id,
                name: s.name,
                mybox_id: s.id_mybox,
                egg_name: s.egg_name,
                egg_icon: s.egg_icon,
                owner: s.owner != 0,
                bedrock: s.is_bedrock != 0,
                egg_id: s.id_egg,
                last_backup_url: s.last_backup,
                restart_warning: non_empty(s.poweraction_message_restart),
                stop_warning: non_empty(s.poweraction_message_stop),
                unavailable_reason: non_empty(s.note),
                expires_at: s.tend,
                support_ref: non_empty(s.hashsupport),
            })
            .collect();
        servers.sort_by_cached_key(|s| s.name.to_lowercase());

        ServersOverview { myboxes, servers }
    }
}

fn server_status(s: &ServerRaw) -> &'static str {
    if s.is_expired != 0 {
        "expired"
    } else if s.is_suspended != 0 {
        "suspended"
    } else if s.is_disabled != 0 {
        "disabled"
    } else if s.hibernation != 0 {
        "hibernation"
    } else {
        "active"
    }
}

fn server_address(s: &ServerRaw) -> String {
    match &s.dns {
        Some(dns) if !dns.is_empty() => dns.clone(),
        _ => format!("{}:{}", s.ip, s.port),
    }
}

/// L'API renvoie beaucoup de chaînes vides là où « pas de valeur » serait plus juste
/// (notes, avertissements de power action) : on les ramène à `None`.
fn non_empty(v: Option<String>) -> Option<String> {
    v.filter(|s| !s.trim().is_empty())
}

/// Complète un nom de fichier d'egg (`minecraft.webp`) en URL CDN. Une valeur déjà absolue est
/// laissée telle quelle : si l'API se met un jour à renvoyer des URLs, rien ne casse.
pub(crate) fn egg_asset_url(icon: Option<&str>, base: &str) -> Option<String> {
    let icon = icon.map(str::trim).filter(|s| !s.is_empty())?;
    if icon.starts_with("http://") || icon.starts_with("https://") {
        return Some(icon.to_string());
    }
    Some(format!("{base}{icon}"))
}

// --- GET /server/{id}/websocket -------------------------------------------

/// Identifiants WebSocket seuls. `GET /server/{id}/websocket` renvoie ~1 Kio là où
/// `GET /server/{id}` en renvoie plusieurs (SFTP, historique, ports…) : à préférer pour le
/// rafraîchissement de token, qui arrive plusieurs fois par heure et par connexion.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WsCredentials {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WsCredentialsData {
    #[serde(default)]
    websocket: WsCredentials,
}

impl From<WsCredentialsData> for WsCredentials {
    fn from(d: WsCredentialsData) -> Self {
        d.websocket
    }
}

// --- GET /user/{id}/servers/websocket (non documenté) -----------------------

/// Identifiants WebSocket de **tous** les serveurs du compte en un appel (endpoint du panel web,
/// cf. `docs/api/REFERENCE.md`). `socket` y joue le rôle de l'`url` de l'endpoint par serveur.
#[derive(Debug, Default, Deserialize)]
pub struct WsBulkData {
    #[serde(default)]
    pub servers: Vec<WsBulkEntry>,
}

#[derive(Debug, Deserialize)]
pub struct WsBulkEntry {
    #[serde(deserialize_with = "lenient_i64")]
    pub id: i64,
    #[serde(default)]
    pub socket: Option<String>,
    #[serde(default)]
    pub token: Option<String>,
}

impl From<WsBulkEntry> for WsCredentials {
    fn from(e: WsBulkEntry) -> Self {
        WsCredentials { url: non_empty(e.socket), token: non_empty(e.token) }
    }
}

// --- POST /servers/live/light/bulk ----------------------------------------

/// Compte de joueurs de plusieurs serveurs en **un seul appel**. Attention : contrairement à
/// `GET /server/{id}/live/light`, la réponse ne porte QUE les joueurs — ni CPU, ni disque, ni
/// statut. C'est une vue de liste, pas un remplaçant du `live_light` complet.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LivePlayers {
    pub server_id: i64,
    pub current: i64,
    pub limit: i64,
}

#[derive(Debug, Deserialize)]
pub struct LiveBulkData {
    /// Valeur `null` observée pour un serveur que l'hôte ne sait pas interroger sur le moment
    /// (vérifié le 2026-08-19) : sans l'`Option`, toute la réponse échouerait à se désérialiser.
    #[serde(default)]
    pub servers: std::collections::HashMap<String, Option<LiveBulkEntry>>,
}

#[derive(Debug, Deserialize)]
pub struct LiveBulkEntry {
    #[serde(default)]
    pub players: Option<PlayersRaw>,
}

#[derive(Debug, Default, Deserialize)]
pub struct PlayersRaw {
    #[serde(default)]
    pub current: i64,
    #[serde(default)]
    pub limit: i64,
}

// --- GET /server/{id}/activity -------------------------------------------

/// Entrée du journal d'audit d'un serveur. Bien plus riche que le `history[]` de
/// `GET /server/{id}` (qui n'a que date/ip/is_staff/action) : elle nomme l'auteur, distingue
/// la catégorie et le résultat, et porte un contexte — la commande tapée, par exemple.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ActivityEntry {
    pub id: i64,
    /// Identifiant d'action : `power.restart`, `console.command`, `sftp.write`…
    pub action: String,
    /// Famille d'action : `power`, `console`, `sftp`…
    pub category: String,
    /// `success` ou l'échec renvoyé par l'hôte.
    pub result: String,
    /// Nom de l'auteur. L'API le fournit ici, contrairement au `history[]` du détail serveur.
    pub actor: Option<String>,
    /// `user`, et vraisemblablement d'autres valeurs côté hébergeur (système, API…).
    pub actor_type: String,
    /// Action du staff de l'hébergeur plutôt que du compte.
    pub staff: bool,
    pub ip: Option<String>,
    /// `YYYY-MM-DD HH:MM:SS.mmm`.
    pub date: String,
    /// Détail lisible quand l'API en fournit un (ex. la commande console exécutée).
    /// ⚠️ Peut contenir ce que l'utilisateur a tapé : à passer par [`crate::redact`] avant
    /// tout envoi vers un LLM ou un service de paste.
    pub context: Option<String>,
}

/// Page de journal d'audit. `total` peut être très grand (2 173 entrées sur un serveur de test) :
/// l'appelant pagine avec `limit`/`offset`.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ActivityPage {
    pub items: Vec<ActivityEntry>,
    pub total: i64,
    pub has_more: bool,
}

#[derive(Debug, Deserialize)]
pub struct ActivityData {
    #[serde(default)]
    pub activity: Vec<ActivityRaw>,
    #[serde(default)]
    pub pagination: ActivityPagination,
}

#[derive(Debug, Default, Deserialize)]
pub struct ActivityPagination {
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Debug, Deserialize)]
pub struct ActivityRaw {
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub action_name: String,
    #[serde(default)]
    pub action_category: String,
    #[serde(default)]
    pub action_result: String,
    #[serde(default)]
    pub actor_name: Option<String>,
    #[serde(default)]
    pub actor_type: String,
    #[serde(default)]
    pub is_staff: bool,
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub context: Option<serde_json::Value>,
}

impl From<ActivityRaw> for ActivityEntry {
    fn from(r: ActivityRaw) -> Self {
        ActivityEntry {
            id: r.id,
            action: r.action_name,
            category: r.action_category,
            result: r.action_result,
            actor: r.actor_name.filter(|a| !a.is_empty()),
            actor_type: r.actor_type,
            staff: r.is_staff,
            ip: r.ip.filter(|i| !i.is_empty()),
            date: r.created_at,
            context: r.context.as_ref().and_then(context_summary),
        }
    }
}

/// Résume le contexte JSON en une ligne affichable. Le cas courant est `{"command": "..."}` ;
/// tout autre objet est rendu en `clé=valeur` plutôt qu'en JSON brut.
fn context_summary(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::Object(map) if map.is_empty() => None,
        serde_json::Value::Object(map) => {
            if let Some(cmd) = map.get("command").and_then(|c| c.as_str()) {
                return Some(cmd.to_string());
            }
            let parts: Vec<String> = map
                .iter()
                .map(|(k, val)| match val {
                    serde_json::Value::String(s) => format!("{k}={s}"),
                    other => format!("{k}={other}"),
                })
                .collect();
            Some(parts.join(" · ")).filter(|s| !s.is_empty())
        }
        // Une chaîne vide doit valoir « pas de contexte » : sans ce bras, elle retombait dans
        // le cas générique et ressortait en `""` littéral.
        serde_json::Value::String(s) => Some(s.clone()).filter(|s| !s.is_empty()),
        serde_json::Value::Null => None,
        other => Some(other.to_string()),
    }
}

// --- GET /site/eggs -------------------------------------------------------

/// Entrée du catalogue d'eggs de l'hébergeur (37 au 2026-08-19) : la table de référence qui
/// relie un `id_egg` à un jeu, sans passer par des mots-clés dans un nom.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Egg {
    pub id: i64,
    pub name: String,
    pub icon_url: Option<String>,
    pub header_url: Option<String>,
    /// Ressources minimales recommandées (cpu en cœurs, ram/disk en Go).
    pub cpu: String,
    pub ram: String,
    pub disk: String,
    pub official: bool,
}

#[derive(Debug, Deserialize)]
pub struct EggsData {
    #[serde(default)]
    pub eggs: Vec<EggRaw>,
}

#[derive(Debug, Deserialize)]
pub struct EggRaw {
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub resources: EggResourcesRaw,
    #[serde(default)]
    pub is_official: i64,
}

#[derive(Debug, Default, Deserialize)]
pub struct EggResourcesRaw {
    #[serde(default)]
    pub cpu: String,
    #[serde(default)]
    pub ram: String,
    #[serde(default)]
    pub disk: String,
}

impl From<EggRaw> for Egg {
    fn from(e: EggRaw) -> Self {
        Egg {
            icon_url: egg_asset_url(e.icon.as_deref(), crate::config::EGG_ICON_BASE),
            header_url: egg_asset_url(e.icon.as_deref(), crate::config::EGG_HEADER_BASE),
            id: e.id,
            name: e.name,
            cpu: e.resources.cpu,
            ram: e.resources.ram,
            disk: e.resources.disk,
            official: e.is_official != 0,
        }
    }
}

// --- GET /server/{id} -----------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct ServerFullData {
    server: ServerObjRaw,
    #[serde(default)]
    websocket: WsRaw,
}

#[derive(Debug, Deserialize)]
struct ServerObjRaw {
    id: i64,
    #[serde(default)]
    name: String,
    #[serde(default)]
    hibernation: i64,
}

#[derive(Debug, Default, Deserialize)]
struct WsRaw {
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    token: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ServerDetails {
    pub id: i64,
    pub name: String,
    pub hibernation: bool,
    pub ws_url: Option<String>,
    pub ws_token: Option<String>,
}

impl From<ServerFullData> for ServerDetails {
    fn from(r: ServerFullData) -> Self {
        ServerDetails {
            id: r.server.id,
            name: r.server.name,
            hibernation: r.server.hibernation != 0,
            ws_url: r.websocket.url.filter(|u| !u.is_empty()),
            ws_token: r.websocket.token.filter(|t| !t.is_empty()),
        }
    }
}

// --- Démarrage / paramètres JVM (GET /server/{id} · settings ; PATCH .../startup/params) ---

#[derive(Debug, Deserialize)]
pub struct StartupData {
    #[serde(default)]
    pub settings: StartupSettings,
}

#[derive(Debug, Default, Deserialize)]
pub struct StartupSettings {
    #[serde(default)]
    pub startup: String,
    /// `null` pour un egg sans JAR (doc OpenAPI) — `default` ne couvre que l'ABSENCE du champ.
    #[serde(default)]
    pub startup_file: Option<String>,
    #[serde(default)]
    pub java_memory: i64,
    #[serde(default)]
    pub image: String,
    /// `null` si l'image n'est pas reconnue (doc OpenAPI).
    #[serde(default)]
    pub id_java_version: Option<i64>,
}

/// Configuration de démarrage d'un serveur (commande Java + contexte).
#[derive(Debug, Clone, Serialize)]
pub struct Startup {
    /// Commande de lancement complète (contient `{{SERVER_JARFILE}}`).
    pub command: String,
    /// Fichier JAR de démarrage (résout `{{SERVER_JARFILE}}`).
    pub jar_file: String,
    /// Mémoire Java allouée (Go).
    pub java_memory: i64,
    /// Image Docker d'exécution.
    pub image: String,
    /// Identifiant de version Java.
    pub java_version: i64,
}

impl From<StartupData> for Startup {
    fn from(d: StartupData) -> Self {
        Startup {
            command: d.settings.startup,
            // Egg sans JAR / image non reconnue : chaîne vide / 0, comme avant (`null` côté API).
            jar_file: d.settings.startup_file.unwrap_or_default(),
            java_memory: d.settings.java_memory,
            image: d.settings.image,
            java_version: d.settings.id_java_version.unwrap_or_default(),
        }
    }
}

// --- GET /server/{id}/live/light ------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveLight {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub cpu: CpuLimits,
    #[serde(default)]
    pub memory: LimitMb,
    #[serde(default)]
    pub disk: LimitMb,
    #[serde(default)]
    pub players: Option<Players>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub motd: Option<String>,
    #[serde(default)]
    pub hostname: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct CpuLimits {
    #[serde(default)]
    pub dedicated: i64,
    #[serde(default)]
    pub flexcore: i64,
    #[serde(default)]
    pub limit: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LimitMb {
    #[serde(default)]
    pub limit: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Players {
    #[serde(default)]
    pub current: i64,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub list: Vec<String>,
}

// --- Désérialisation tolérante ---------------------------------------------
//
// Pour les endpoints décrits par l'OpenAPI officielle mais jamais observés au banc : l'API (PHP)
// peut sérialiser un entier documenté en flottant ou en chaîne, et un drapeau en `0/1` ou en
// booléen. Une valeur inattendue retombe sur le défaut au lieu de faire échouer TOUTE la réponse.

pub(crate) fn lenient_f64<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0),
        serde_json::Value::String(s) => s.trim().parse().unwrap_or(0.0),
        serde_json::Value::Bool(b) => f64::from(u8::from(b)),
        _ => 0.0,
    })
}

pub(crate) fn lenient_i64<'de, D: serde::Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    lenient_f64(d).map(|f| f.round() as i64)
}

fn lenient_opt_i64<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::Null => None,
        serde_json::Value::Number(n) => n.as_f64().map(|f| f.round() as i64),
        serde_json::Value::String(s) => s.trim().parse::<f64>().ok().map(|f| f.round() as i64),
        _ => None,
    })
}

/// Chaîne tolérante : un nombre ou un booléen est converti en texte, `null` donne une chaîne vide.
pub(crate) fn lenient_string<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) => s,
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        _ => String::new(),
    })
}

pub(crate) fn lenient_bool<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::Bool(b) => b,
        serde_json::Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        serde_json::Value::String(s) => matches!(s.trim(), "1" | "true"),
        _ => false,
    })
}

// --- GET /server/{id}/live (OpenAPI `ServerLiveData`) -----------------------
//
// Complète `live/light` : consommation INSTANTANÉE (CPU dont FlexCore, RAM, disque), compteurs
// réseau et uptime — sans ouvrir de WebSocket. Les blocs de consommation sont absents d'un serveur
// éteint ; ceux du jeu (joueurs, version…) n'existent que serveur `online`, et selon le jeu.

/// État temps réel complet d'un serveur.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ServerLive {
    /// `online` | `starting` | `stopping` | `offline`.
    #[serde(default)]
    pub state: String,
    /// Statut interne de l'hôte (`null` si éteint sans état remonté).
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub stats: LiveStats,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveStats {
    /// Absent si le serveur est éteint (de même pour `memory`, `disk`, `network`).
    #[serde(default)]
    pub cpu: Option<LiveCpu>,
    #[serde(default)]
    pub memory: Option<LiveUsage>,
    #[serde(default)]
    pub disk: Option<LiveUsage>,
    #[serde(default)]
    pub network: Option<LiveNetwork>,
    /// Présent seulement serveur `online`.
    #[serde(default)]
    pub uptime: Option<LiveUptime>,
    /// Présents seulement serveur `online`, et selon le jeu.
    #[serde(default)]
    pub players: Option<Players>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub motd: Option<String>,
    #[serde(default)]
    pub hostname: Option<String>,
}

/// CPU en **centièmes de cœur** (100 = 1 cœur).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveCpu {
    /// Consommation instantanée.
    #[serde(default, deserialize_with = "lenient_f64")]
    pub current: f64,
    #[serde(default, deserialize_with = "lenient_i64")]
    pub dedicated: i64,
    /// CPU partagé supplémentaire de l'offre.
    #[serde(default, deserialize_with = "lenient_i64")]
    pub flexcore: i64,
    /// Total disponible (dédié + FlexCore).
    #[serde(default, deserialize_with = "lenient_i64")]
    pub limit: i64,
    #[serde(default, deserialize_with = "lenient_i64")]
    pub percent: i64,
    /// La consommation dépasse le CPU dédié : le serveur puise dans le FlexCore.
    #[serde(default, deserialize_with = "lenient_bool")]
    pub is_bursting: bool,
}

/// RAM ou disque, en **Mo**.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveUsage {
    #[serde(default, deserialize_with = "lenient_i64")]
    pub current: i64,
    #[serde(default, deserialize_with = "lenient_i64")]
    pub limit: i64,
    #[serde(default, deserialize_with = "lenient_i64")]
    pub percent: i64,
}

/// Compteurs réseau **cumulés** (octets) remontés par le daemon de l'hôte.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveNetwork {
    #[serde(default, deserialize_with = "lenient_i64")]
    pub rx_bytes: i64,
    #[serde(default, deserialize_with = "lenient_i64")]
    pub tx_bytes: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveUptime {
    #[serde(default, deserialize_with = "lenient_i64")]
    pub total_seconds: i64,
}

// --- GET/PATCH /server/{id}/properties ---------------------------------------

/// Réglages du serveur (`server.properties` pour Minecraft), lus via l'API : ni SFTP ni droit de
/// fichier requis (permission `settings_view`). Modification une clé à la fois, effet au prochain
/// démarrage.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(from = "ServerPropertiesRaw")]
pub struct ServerProperties {
    /// Type de réglages renvoyé par l'hôte (`server_properties`).
    pub kind: String,
    /// Clé → valeur, triées par clé ; valeurs en texte, telles qu'écrites dans le fichier.
    pub properties: std::collections::BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct ServerPropertiesRaw {
    #[serde(default)]
    properties_type: String,
    /// Objet `clé → valeur` ; un PHP sans réglage le sérialise en `[]`, d'où `Value`.
    #[serde(default)]
    properties: serde_json::Value,
}

impl From<ServerPropertiesRaw> for ServerProperties {
    fn from(r: ServerPropertiesRaw) -> Self {
        let properties = match r.properties {
            serde_json::Value::Object(map) => map
                .into_iter()
                .map(|(k, v)| {
                    let v = match v {
                        serde_json::Value::String(s) => s,
                        serde_json::Value::Null => String::new(),
                        other => other.to_string(),
                    };
                    (k, v)
                })
                .collect(),
            _ => Default::default(),
        };
        ServerProperties {
            kind: r.properties_type,
            properties,
        }
    }
}

/// Réglages au contenu secret : jamais renvoyés tels quels à un modèle (outil MCP).
pub fn is_secret_property(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    ["password", "secret", "token"].iter().any(|s| k.contains(s))
}

// --- GET /mybox/{id} (OpenAPI `MyBoxData`) -------------------------------------

/// Détail d'une MyBox : abonnement, ressources restantes, offre et serveurs. Les noms de champs
/// de l'API sont normalisés (`rename(deserialize)` : n'agit qu'à la lecture, le JSON exposé garde
/// nos noms ; l'offre porte à la fois `disk` et `disk_total`, d'où pas d'`alias`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MyBoxDetails {
    pub mybox: MyBoxInfo,
    #[serde(default)]
    pub offer: MyBoxOffer,
    #[serde(default)]
    pub servers: Vec<MyBoxServer>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MyBoxInfo {
    #[serde(default, deserialize_with = "lenient_i64")]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    /// Échéance brute (`AAAA-MM-JJ hh:mm:ss`).
    #[serde(default, rename(deserialize = "tend"))]
    pub expires_at: String,
    /// Jours avant l'échéance (0 si expirée).
    #[serde(default, rename(deserialize = "tend_days"), deserialize_with = "lenient_i64")]
    pub days_left: i64,
    /// Jours avant la **suppression** — seulement pour une MyBox expirée.
    #[serde(default, deserialize_with = "lenient_opt_i64")]
    pub deletion_days: Option<i64>,
    /// Faux pour un sous-utilisateur.
    #[serde(default, deserialize_with = "lenient_bool")]
    pub owner: bool,
    /// Renouvellement automatique actif : l'échéance n'est pas une menace.
    #[serde(default, rename(deserialize = "subscription"), deserialize_with = "lenient_bool")]
    pub auto_renew: bool,
    #[serde(default, rename(deserialize = "is_free"), deserialize_with = "lenient_bool")]
    pub free: bool,
    #[serde(default, rename(deserialize = "is_trial"), deserialize_with = "lenient_bool")]
    pub trial: bool,
    #[serde(default, rename(deserialize = "is_pro"), deserialize_with = "lenient_bool")]
    pub pro: bool,
    #[serde(default, rename(deserialize = "is_expired"), deserialize_with = "lenient_bool")]
    pub expired: bool,
    #[serde(default, rename(deserialize = "is_suspended"), deserialize_with = "lenient_bool")]
    pub suspended: bool,
    /// Cœurs CPU encore allouables à un serveur.
    #[serde(default, deserialize_with = "lenient_f64")]
    pub cpu_remaining: f64,
    /// RAM (Go) encore allouable.
    #[serde(default, deserialize_with = "lenient_f64")]
    pub ram_remaining: f64,
}

/// Offre de la MyBox (ressources totales).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MyBoxOffer {
    #[serde(default)]
    pub name: String,
    #[serde(default, deserialize_with = "lenient_f64")]
    pub price: f64,
    /// Cœurs CPU.
    #[serde(default, deserialize_with = "lenient_i64")]
    pub cpu: i64,
    /// RAM (Go).
    #[serde(default, deserialize_with = "lenient_i64")]
    pub ram: i64,
    /// Disque total, extensions comprises (Go).
    #[serde(default, rename(deserialize = "disk_total"), deserialize_with = "lenient_i64")]
    pub disk: i64,
    /// Nombre de bases de données autorisées.
    #[serde(default, rename(deserialize = "dbnb"), deserialize_with = "lenient_i64")]
    pub databases: i64,
    /// Taille maximale par base (Go).
    #[serde(default, rename(deserialize = "dbsize"), deserialize_with = "lenient_i64")]
    pub database_size: i64,
    /// Nombre maximal de serveurs **actifs** (`pods` ; les serveurs en pause n'en consomment pas).
    /// Voir `docs/api/MYBOX.md`.
    #[serde(default, rename(deserialize = "pods"), deserialize_with = "lenient_i64")]
    pub max_servers: i64,
}

/// Serveur d'une MyBox, avec les ressources qui lui sont allouées.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MyBoxServer {
    #[serde(default, deserialize_with = "lenient_i64")]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub egg_name: String,
    /// Cœurs CPU alloués.
    #[serde(default, deserialize_with = "lenient_i64")]
    pub cpu: i64,
    /// RAM allouée (Go).
    #[serde(default, deserialize_with = "lenient_i64")]
    pub ram: i64,
    #[serde(default, deserialize_with = "lenient_bool")]
    pub disabled: bool,
    #[serde(default)]
    pub location: String,
}

// --- GET /server/{id}/console/logs ----------------------------------------

#[derive(Debug, Deserialize)]
pub struct ConsoleLogs {
    #[serde(default)]
    pub logs: Vec<String>,
}

// --- SFTP -----------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct SftpData {
    #[serde(default)]
    pub sftp: Option<SftpCreds>,
}

/// `data` de `PATCH /server/{id}/sftp` : le nouveau mot de passe SFTP du compte. Pas de `Debug`.
#[derive(Deserialize)]
pub struct SftpPasswordData {
    pub password: String,
}

#[derive(Clone, Deserialize)]
pub struct SftpCreds {
    pub host: String,
    #[serde(default = "default_sftp_port")]
    pub port: u16,
    pub user: String,
    /// Vide quand l'API ne le transmet pas (cas actuel) : voir `sftp::connect`.
    #[serde(default)]
    pub password: String,
}

/// `Debug` écrit à la main : le mot de passe ne doit jamais finir dans un journal.
impl std::fmt::Debug for SftpCreds {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SftpCreds")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("user", &self.user)
            .field("password", &if self.password.is_empty() { "<absent>" } else { "<masqué>" })
            .finish()
    }
}

/// Identité du serveur SFTP d'un serveur, pour la confirmer après un changement d'empreinte.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SftpHostKey {
    /// `hôte:port`.
    pub host: String,
    /// Empreinte mémorisée (`SHA256:…`), absente avant le premier contact.
    pub known_fingerprint: Option<String>,
    pub known_algorithm: Option<String>,
    /// Empreinte présentée par le serveur lors du dernier refus, à accepter ou non.
    pub presented_fingerprint: Option<String>,
    pub presented_algorithm: Option<String>,
}

fn default_sftp_port() -> u16 {
    2022
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SftpEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<i64>,
}

// --- Marketplace (mods & plugins : Modrinth / CurseForge / SpigotMC) -------
//
// L'API expose des catalogues normalisés. Les items « mods » et « plugins » partagent
// presque le même schéma ; les rares divergences sont absorbées par des `alias` serde
// (`testedVersions` → `game_versions`) et des `default`. L'`id` est tantôt une chaîne
// (Modrinth) tantôt un nombre (CurseForge/SpigotMC) → capturé en `Value` puis normalisé.

/// Convertit un `id` JSON (chaîne **ou** nombre) en chaîne.
fn value_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

#[derive(Debug, Deserialize)]
pub struct McVersionsData {
    #[serde(default)]
    pub versions: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct IconRaw {
    #[serde(default)]
    url: String,
    /// SpigotMC fournit l'icône en base64 (utilisable en `data:` — pratique hors-ligne).
    #[serde(default)]
    data: String,
}

/// Item de catalogue tel que renvoyé par l'API (clé `mods` OU `plugins`).
#[derive(Debug, Deserialize)]
pub struct MarketListRaw {
    #[serde(default, alias = "plugins")]
    pub mods: Vec<MarketItemRaw>,
    #[serde(default)]
    pub total_hits: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct MarketItemRaw {
    #[serde(default)]
    id: serde_json::Value,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    tag: String,
    #[serde(default)]
    downloads: i64,
    #[serde(default)]
    icon: IconRaw,
    #[serde(default, alias = "testedVersions")]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    #[serde(default)]
    source: String,
    #[serde(default)]
    premium: bool,
    /// SpigotMC : téléchargement externe (le jar n'est pas hébergé sur Spigot) → non installable.
    #[serde(default)]
    external: bool,
    #[serde(default)]
    curseforge_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MarketItem {
    /// Identifiant natif de la source (slug Modrinth via `slug`, id numérique CF/Spigot).
    pub id: String,
    pub slug: String,
    pub name: String,
    pub tag: String,
    pub downloads: i64,
    pub icon_url: Option<String>,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub source: String,
    /// Payant/restreint → non installable via MineStrator (l'API renvoie 403).
    pub premium: bool,
    /// Téléchargement externe (SpigotMC) → non installable non plus.
    pub external: bool,
    pub external_url: Option<String>,
}

impl From<MarketItemRaw> for MarketItem {
    fn from(r: MarketItemRaw) -> Self {
        // Icône : URL http(s) directe si présente, sinon base64 SpigotMC en data URI.
        let icon_url = if r.icon.url.starts_with("http") {
            Some(r.icon.url)
        } else if !r.icon.data.is_empty() {
            Some(format!("data:image/png;base64,{}", r.icon.data))
        } else {
            None
        };
        MarketItem {
            id: value_to_string(&r.id),
            slug: r.slug,
            name: r.name,
            tag: r.tag,
            downloads: r.downloads,
            icon_url,
            game_versions: r.game_versions,
            loaders: r.loaders,
            source: r.source,
            premium: r.premium,
            external: r.external,
            external_url: r.curseforge_url,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MarketPage {
    pub items: Vec<MarketItem>,
    pub total_hits: Option<i64>,
}

impl From<MarketListRaw> for MarketPage {
    fn from(r: MarketListRaw) -> Self {
        MarketPage {
            items: r.mods.into_iter().map(MarketItem::from).collect(),
            total_hits: r.total_hits,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct MarketVersionsRaw {
    #[serde(default)]
    pub versions: Vec<MarketVersionRaw>,
}

#[derive(Debug, Deserialize)]
pub struct MarketVersionRaw {
    #[serde(default)]
    id: serde_json::Value,
    #[serde(default)]
    version_number: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    #[serde(default)]
    release_type: String,
    #[serde(default)]
    downloads: Option<i64>,
    #[serde(default)]
    date_published: String,
    #[serde(default)]
    filename: Option<String>,
    #[serde(default)]
    file_size: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MarketVersion {
    pub id: String,
    pub version_number: String,
    pub name: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub release_type: String,
    pub downloads: Option<i64>,
    pub date_published: String,
    pub filename: Option<String>,
    pub file_size: Option<i64>,
}

impl From<MarketVersionRaw> for MarketVersion {
    fn from(r: MarketVersionRaw) -> Self {
        MarketVersion {
            id: value_to_string(&r.id),
            version_number: r.version_number,
            name: r.name,
            game_versions: r.game_versions,
            loaders: r.loaders,
            release_type: r.release_type,
            downloads: r.downloads,
            date_published: r.date_published,
            filename: r.filename,
            file_size: r.file_size,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct InstalledRaw {
    #[serde(default, alias = "plugins")]
    pub mods: Vec<InstalledItemRaw>,
}

#[derive(Debug, Deserialize)]
pub struct InstalledItemRaw {
    #[serde(default)]
    name: String,
    #[serde(default)]
    filename: String,
    #[serde(default)]
    version: String,
    #[serde(default = "default_true")]
    enabled: bool,
    #[serde(default)]
    loader: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct InstalledItem {
    pub name: String,
    pub filename: String,
    pub version: String,
    pub enabled: bool,
    pub loader: String,
}

impl From<InstalledItemRaw> for InstalledItem {
    fn from(r: InstalledItemRaw) -> Self {
        InstalledItem {
            name: r.name,
            filename: r.filename,
            version: r.version,
            enabled: r.enabled,
            loader: r.loader,
        }
    }
}

/// Un backup **quotidien automatique** d'un serveur (`GET /server/{id}/backups`, récents d'abord).
/// On ne peut que les lister et les restaurer (pas de création à la demande côté API).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Backup {
    pub id: i64,
    /// Taille en octets.
    pub size: i64,
    /// Horodatage « YYYY-MM-DD HH:MM:SS ».
    pub date: String,
}

#[derive(Debug, Deserialize)]
pub struct BackupsData {
    #[serde(default)]
    pub backups: Vec<Backup>,
}

/// `data` d'un lien de téléchargement signé (`…/backup/download/{id}`,
/// `…/snapshot/download/{id}`), valable 24 h. Jeton porteur : pas de `Debug`, pour qu'il ne
/// finisse jamais dans un journal.
#[derive(Deserialize)]
pub struct DownloadLinkData {
    pub link: String,
}

/// Un **snapshot** créé à la demande (`GET /user/{id}/snapshots`). Point de sauvegarde rapide —
/// le bon filet AVANT une correction risquée (il est plus rapide à produire qu'un backup).
///
/// Désérialisé via [`SnapshotRaw`] : l'API (doc OpenAPI officielle) renvoie l'id sous forme de
/// **chaîne `job_{job_id}`** pendant une création, et la taille en **Ko**.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "SnapshotRaw")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Snapshot {
    /// Id du snapshot ; `None` tant qu'il est en cours de création (pas encore restaurable ni
    /// supprimable) — `job_id` est alors renseigné.
    pub id: Option<i64>,
    pub name: String,
    /// Type d'univers (« Minecraft »). Champ `type` de l'API, renommé (mot réservé).
    pub kind: String,
    /// Taille en **octets** (convertie depuis les Ko de l'API).
    pub size: i64,
    pub date: String,
    /// État (doc OpenAPI) : 0 = en attente, 1 = disponible, 2 = en création.
    pub status: i64,
    pub is_legacy: bool,
    /// Présents pour une création EN COURS de traitement (permet le suivi par polling) ; absents
    /// pour un snapshot déjà prêt.
    pub progress: Option<i64>,
    pub job_id: Option<i64>,
}

/// Forme brute de l'API, avant normalisation en [`Snapshot`].
#[derive(Deserialize)]
struct SnapshotRaw {
    /// Entier, ou chaîne `job_{job_id}` pour une création en cours.
    id: serde_json::Value,
    #[serde(default)]
    name: String,
    #[serde(rename = "type", default)]
    kind: String,
    /// En Ko.
    #[serde(default)]
    size: i64,
    #[serde(default)]
    date: String,
    #[serde(default)]
    status: i64,
    #[serde(default)]
    is_legacy: bool,
    #[serde(default)]
    progress: Option<i64>,
    #[serde(default)]
    job_id: Option<i64>,
}

impl From<SnapshotRaw> for Snapshot {
    fn from(r: SnapshotRaw) -> Self {
        let (id, job_from_id) = match &r.id {
            serde_json::Value::Number(n) => (n.as_i64(), None),
            serde_json::Value::String(s) => match s.strip_prefix("job_") {
                Some(job) => (None, job.parse().ok()),
                // Id numérique sérialisé en chaîne : on l'accepte.
                None => (s.parse().ok(), None),
            },
            _ => (None, None),
        };
        Snapshot {
            id,
            name: r.name,
            kind: r.kind,
            size: r.size.saturating_mul(1024),
            date: r.date,
            status: r.status,
            is_legacy: r.is_legacy,
            progress: r.progress,
            job_id: r.job_id.or(job_from_id),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SnapshotsData {
    #[serde(default)]
    pub snapshots: Vec<Snapshot>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn snapshot_list_survives_a_creation_in_progress() {
        // Doc OpenAPI : pendant une création, `id` est la chaîne `job_{job_id}` ; la taille est
        // en Ko. Avant le correctif, ce seul élément faisait échouer TOUTE la liste.
        let data: SnapshotsData = serde_json::from_value(json!({ "snapshots": [
            { "id": 321, "name": "Avant MAJ", "type": "Minecraft Java", "size": 2, "status": 1 },
            { "id": "job_987", "name": "En cours", "status": 2, "progress": 40 }
        ]}))
        .unwrap();
        let [ready, pending] = data.snapshots.as_slice() else {
            panic!("2 snapshots attendus");
        };
        assert_eq!(ready.id, Some(321));
        assert_eq!(ready.size, 2048, "Ko → octets");
        assert_eq!(ready.kind, "Minecraft Java");
        assert_eq!(pending.id, None);
        assert_eq!(pending.job_id, Some(987));
        assert_eq!(pending.progress, Some(40));
    }

    #[test]
    fn server_live_online_with_all_blocks() {
        let live: ServerLive = serde_json::from_value(json!({
            "state": "online", "status": "running",
            "stats": {
                "state": "online",
                "cpu": { "current": 152.4, "dedicated": 100, "flexcore": 100, "limit": 200,
                         "percent": 152, "is_bursting": true },
                "memory": { "current": 3072, "limit": 4096, "percent": 75 },
                "disk": { "current": 10240, "limit": 20480, "percent": 50 },
                "network": { "rx_bytes": 123456789, "tx_bytes": 987654 },
                "uptime": { "days": 1, "hours": 2, "minutes": 3, "total_seconds": 93780 },
                "players": { "current": 2, "limit": 20, "list": ["Alex", "Steve"] },
                "version": "1.21.4", "motd": "Bienvenue", "hostname": "play.example.net"
            }
        }))
        .unwrap();
        assert_eq!(live.state, "online");
        let cpu = live.stats.cpu.unwrap();
        assert!(cpu.is_bursting);
        assert_eq!((cpu.limit, cpu.percent), (200, 152));
        assert_eq!(live.stats.memory.unwrap().current, 3072);
        assert_eq!(live.stats.network.unwrap().rx_bytes, 123_456_789);
        assert_eq!(live.stats.uptime.unwrap().total_seconds, 93_780);
        assert_eq!(live.stats.players.unwrap().list, ["Alex", "Steve"]);
    }

    #[test]
    fn server_live_offline_and_loose_numbers() {
        // Éteint : ni consommation ni infos de jeu.
        let off: ServerLive =
            serde_json::from_value(json!({ "state": "offline", "status": null, "stats": { "state": "offline" } }))
                .unwrap();
        assert!(off.stats.cpu.is_none() && off.stats.players.is_none());
        // Entiers sérialisés en flottant/chaîne, drapeau en 0/1 : tolérés.
        let loose: ServerLive = serde_json::from_value(json!({
            "state": "starting",
            "stats": { "cpu": { "current": "12.5", "limit": 100.0, "percent": "13", "is_bursting": 0 },
                       "memory": { "current": 512.6 } }
        }))
        .unwrap();
        let cpu = loose.stats.cpu.unwrap();
        assert_eq!((cpu.current, cpu.limit, cpu.percent, cpu.is_bursting), (12.5, 100, 13, false));
        assert_eq!(loose.stats.memory.unwrap().current, 513);
    }

    #[test]
    fn server_properties_are_sorted_strings() {
        let p: ServerProperties = serde_json::from_value(json!({
            "properties_type": "server_properties",
            "properties": { "pvp": "true", "max-players": 20, "difficulty": "easy", "motd": null }
        }))
        .unwrap();
        assert_eq!(p.kind, "server_properties");
        let keys: Vec<&str> = p.properties.keys().map(String::as_str).collect();
        assert_eq!(keys, ["difficulty", "max-players", "motd", "pvp"]);
        assert_eq!(p.properties["max-players"], "20", "nombre → texte");
        assert_eq!(p.properties["motd"], "");
        // PHP sérialise un tableau associatif vide en `[]`.
        let empty: ServerProperties =
            serde_json::from_value(json!({ "properties_type": "x", "properties": [] })).unwrap();
        assert!(empty.properties.is_empty());
        assert!(is_secret_property("rcon.password"));
        assert!(!is_secret_property("max-players"));
    }

    #[test]
    fn mybox_details_normalized() {
        let d: MyBoxDetails = serde_json::from_value(json!({
            "mybox": { "id": 42, "name": "Principale", "tend": "2026-12-01 00:00:00", "tend_days": 14,
                       "owner": 1, "subscription": 1, "is_free": 0, "is_trial": 0, "is_pro": 1,
                       "is_expired": 0, "is_suspended": 0, "cpu_remaining": 1.5, "ram_remaining": 4 },
            // L'offre porte `disk` ET `disk_total` : c'est le total qui est retenu.
            "offer": { "id": 7, "name": "MyBox L", "price": 12.99, "cpu": 4, "ram": 16, "disk": 100,
                       "disk_total": 150, "dbsize": 5, "dbnb": 3, "pods": 1 },
            "servers": [{ "id": 1, "name": "Survie", "egg": 3, "egg_name": "Paper", "ip": "203.0.113.1",
                          "cpu": 2, "ram": 8, "disabled": 0, "location": "Gravelines" }]
        }))
        .unwrap();
        assert!(d.mybox.auto_renew && d.mybox.pro && d.mybox.owner);
        assert_eq!((d.mybox.days_left, d.mybox.deletion_days), (14, None));
        assert_eq!(d.mybox.expires_at, "2026-12-01 00:00:00");
        assert_eq!(d.mybox.ram_remaining, 4.0);
        assert_eq!((d.offer.disk, d.offer.databases, d.offer.max_servers), (150, 3, 1));
        assert_eq!(d.servers[0].ram, 8);
        // Le JSON exposé garde NOS noms, pas ceux de l'API.
        let out = serde_json::to_value(&d).unwrap();
        assert_eq!(out["mybox"]["auto_renew"], true);
        assert!(out["mybox"].get("subscription").is_none());

        let expired: MyBoxDetails = serde_json::from_value(json!({
            "mybox": { "id": 1, "tend_days": 0, "deletion_days": "5", "is_expired": true }
        }))
        .unwrap();
        assert!(expired.mybox.expired);
        assert_eq!(expired.mybox.deletion_days, Some(5));
    }

    #[test]
    fn snapshot_job_id_field_wins_over_the_id_string() {
        let s: Snapshot =
            serde_json::from_value(json!({ "id": "job_1", "job_id": 2, "status": 2 })).unwrap();
        assert_eq!((s.id, s.job_id), (None, Some(2)));
    }

    #[test]
    fn startup_accepts_null_jar_and_java_version() {
        let d: StartupData = serde_json::from_value(json!({ "settings": {
            "startup": "./bedrock_server", "startup_file": null, "id_java_version": null,
            "java_memory": 0, "image": "ghcr.io/pterodactyl/yolks:debian"
        }}))
        .unwrap();
        let s = Startup::from(d);
        assert_eq!(s.jar_file, "");
        assert_eq!(s.java_version, 0);
    }

    #[test]
    fn safe_file_name_keeps_only_the_last_segment() {
        use crate::sftp::safe_file_name;
        // Cas nominal.
        assert_eq!(safe_file_name("IMG_2026.jpg").unwrap(), "IMG_2026.jpg");
        // Traversée : le nom vient du système hôte, il ne doit pas pouvoir sortir du dossier.
        assert_eq!(safe_file_name("../../authorized_keys").unwrap(), "authorized_keys");
        assert_eq!(safe_file_name("/etc/passwd").unwrap(), "passwd");
        assert_eq!(safe_file_name(r"dir\sub\file.txt").unwrap(), "file.txt");
    }

    #[test]
    fn safe_file_name_rejects_what_is_not_a_name() {
        use crate::sftp::safe_file_name;
        for bad in ["", "   ", "..", ".", "foo/..", "bar/"] {
            assert!(safe_file_name(bad).is_err(), "« {bad} » doit être refusé");
        }
    }

    #[test]
    fn activity_context_prefers_the_command() {
        // Cas le plus courant : `console.command` porte la commande tapée.
        assert_eq!(context_summary(&json!({"command": "list"})).as_deref(), Some("list"));
    }

    #[test]
    fn activity_context_renders_other_objects_readably() {
        // Un objet quelconque est rendu en `clé=valeur`, pas en JSON brut.
        let c = context_summary(&json!({"file": "server.properties"}));
        assert_eq!(c.as_deref(), Some("file=server.properties"));
    }

    #[test]
    fn activity_context_ignores_empty_values() {
        assert!(context_summary(&json!(null)).is_none());
        assert!(context_summary(&json!({})).is_none());
        assert!(context_summary(&json!("")).is_none());
    }

    #[test]
    fn activity_entry_maps_api_fields() {
        // Les noms diffèrent entre l'API (`action_name`, `created_at`) et notre modèle.
        let raw: ActivityRaw = serde_json::from_value(json!({
            "id": 9810035,
            "action_name": "power.restart",
            "action_category": "power",
            "action_result": "success",
            "actor_type": "user",
            "actor_name": "Wasab_II",
            "ip": "82.65.221.183",
            "is_staff": false,
            "created_at": "2026-08-19 22:41:27.704",
            "context": null
        }))
        .expect("désérialisation");
        let e = ActivityEntry::from(raw);
        assert_eq!(e.action, "power.restart");
        assert_eq!(e.actor.as_deref(), Some("Wasab_II"));
        assert!(!e.staff);
        assert_eq!(e.date, "2026-08-19 22:41:27.704");
        assert!(e.context.is_none());
    }
}
