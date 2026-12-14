/**
 * Gestionnaire d'onglets du workspace.
 *
 * Modèle : un onglet « Home » permanent (liste des serveurs) + N onglets serveur.
 * Un onglet serveur cible un couple (serveur, vue) — Console, SFTP, Aperçu…
 * Plusieurs onglets peuvent viser le **même** serveur et la **même** vue (doublons
 * autorisés), chacun avec son propre `id` d'instance — sauf l'Aperçu, unique par serveur.
 *
 * L'Aperçu n'a pas d'onglet visible : la tête du groupe du serveur (son nom) le représente dans
 * la barre. Il reste un onglet du store pour garder son panneau monté comme les autres.
 * Un nouvel onglet d'un serveur déjà ouvert se range à la suite des siens (groupe soudé).
 *
 * Important : les panneaux inactifs restent montés (voir Workspace.svelte). Le store
 * ne gère donc que l'identité et l'ordre des onglets, pas leur cycle de vie interne
 * (une console garde sa connexion WS quand on change d'onglet).
 */

import { uid } from '#lib/util/id.ts';

export type ServerView =
  | 'overview'
  | 'console'
  | 'sftp'
  | 'players'
  | 'mods'
  | 'assistant'
  | 'backups'
  | 'automations'
  | 'settings';

export interface HomeTab {
  id: string;
  kind: 'home';
}

export interface SettingsTab {
  id: string;
  kind: 'settings';
}

export interface CopilotTab {
  id: string;
  kind: 'copilot';
}

export interface NotificationsTab {
  id: string;
  kind: 'notifications';
}

/** Gestion des MyBox (ressources, création, redimensionnement, suppression de serveurs). */
export interface MyBoxesTab {
  id: string;
  kind: 'myboxes';
}

/** Réseaux proxy (Velocity, BungeeCord) : schéma, ping, liaison, préréglages. */
export interface NetworkTab {
  id: string;
  kind: 'network';
}

export interface ServerTab {
  id: string;
  kind: 'server';
  serverId: number;
  serverName: string;
  view: ServerView;
}

export type Tab =
  | HomeTab
  | SettingsTab
  | CopilotTab
  | NotificationsTab
  | MyBoxesTab
  | NetworkTab
  | ServerTab;

/** Métadonnées d'affichage par vue (ordre = ordre des actions dans l'UI). `icon` = nom dans Icon.svelte. */
export const VIEWS: { id: ServerView; icon: string; ready: boolean }[] = [
  { id: 'overview', icon: 'gauge', ready: true },
  { id: 'console', icon: 'terminal', ready: true },
  { id: 'sftp', icon: 'folder', ready: true },
  { id: 'players', icon: 'users', ready: true },
  { id: 'mods', icon: 'package', ready: true },
  { id: 'assistant', icon: 'message-circle', ready: true },
  { id: 'backups', icon: 'hard-drive', ready: true },
  { id: 'automations', icon: 'clock', ready: true },
  { id: 'settings', icon: 'settings', ready: true },
];

export function viewMeta(view: ServerView) {
  return VIEWS.find((v) => v.id === view) ?? VIEWS[0];
}

const HOME_ID = 'home';

class TabManager {
  tabs = $state<Tab[]>([{ id: HOME_ID, kind: 'home' }]);
  activeId = $state<string>(HOME_ID);

  activate(id: string): void {
    if (this.tabs.some((t) => t.id === id)) this.activeId = id;
  }

  focusHome(): void {
    this.activeId = HOME_ID;
  }

  /** Ouvre (ou focus) l'onglet Réglages — unique. */
  openSettings(): void {
    const existing = this.tabs.find((t) => t.kind === 'settings');
    if (existing) {
      this.activeId = existing.id;
      return;
    }
    const tab: SettingsTab = { id: uid(), kind: 'settings' };
    this.tabs.push(tab);
    this.activeId = tab.id;
  }

  /** Ouvre (ou focus) l'onglet Copilote — unique. */
  openCopilot(): void {
    const existing = this.tabs.find((t) => t.kind === 'copilot');
    if (existing) {
      this.activeId = existing.id;
      return;
    }
    const tab: CopilotTab = { id: uid(), kind: 'copilot' };
    this.tabs.push(tab);
    this.activeId = tab.id;
  }

  /** Ouvre (ou focus) l'onglet Notifications — unique. */
  openNotifications(): void {
    const existing = this.tabs.find((t) => t.kind === 'notifications');
    if (existing) {
      this.activeId = existing.id;
      return;
    }
    const tab: NotificationsTab = { id: uid(), kind: 'notifications' };
    this.tabs.push(tab);
    this.activeId = tab.id;
  }

  /** Ouvre (ou focus) l'onglet de gestion des MyBox — unique. */
  openMyboxes(): void {
    const existing = this.tabs.find((t) => t.kind === 'myboxes');
    if (existing) {
      this.activeId = existing.id;
      return;
    }
    const tab: MyBoxesTab = { id: uid(), kind: 'myboxes' };
    this.tabs.push(tab);
    this.activeId = tab.id;
  }

  /** Ouvre (ou focus) l'onglet Réseau — unique. */
  openNetwork(): void {
    const existing = this.tabs.find((t) => t.kind === 'network');
    if (existing) {
      this.activeId = existing.id;
      return;
    }
    const tab: NetworkTab = { id: uid(), kind: 'network' };
    this.tabs.push(tab);
    this.activeId = tab.id;
  }

  /** Focus un onglet (serveur, vue) existant s'il y en a un, sinon en ouvre un. */
  focusOrOpen(serverId: number, serverName: string, view: ServerView): void {
    const existing = this.tabs.find(
      (t): t is ServerTab => t.kind === 'server' && t.serverId === serverId && t.view === view
    );
    if (existing) {
      this.activeId = existing.id;
      return;
    }
    this.openNew(serverId, serverName, view);
  }

  /**
   * Ouvre un nouvel onglet (doublons autorisés), sauf pour l'Aperçu, unique par serveur : celui
   * qui existe est alors simplement activé.
   */
  openNew(serverId: number, serverName: string, view: ServerView): void {
    if (view === 'overview') {
      const existing = this.overviewOf(serverId);
      if (existing) {
        this.activeId = existing.id;
        return;
      }
    }
    const tab: ServerTab = { id: uid(), kind: 'server', serverId, serverName, view };
    this.tabs.splice(this.insertIndex(serverId, view), 0, tab);
    this.activeId = tab.id;
  }

  /** Onglet Aperçu d'un serveur (sans onglet visible : la tête de son groupe le représente). */
  overviewOf(serverId: number): ServerTab | undefined {
    return this.tabs.find(
      (t): t is ServerTab => t.kind === 'server' && t.serverId === serverId && t.view === 'overview'
    );
  }

  /**
   * Où ranger un nouvel onglet : à la suite des onglets déjà ouverts du serveur (l'Aperçu en tête
   * de son groupe), pour qu'ils restent soudés ; à la fin s'il n'en a aucun.
   */
  private insertIndex(serverId: number, view: ServerView): number {
    let first = -1;
    let last = -1;
    this.tabs.forEach((t, i) => {
      if (t.kind !== 'server' || t.serverId !== serverId) return;
      if (first === -1) first = i;
      last = i;
    });
    if (last === -1) return this.tabs.length;
    return view === 'overview' ? first : last + 1;
  }

  /** Ferme tous les onglets d'un serveur, son Aperçu compris. */
  closeServer(serverId: number): void {
    const first = this.tabs.findIndex((t) => t.kind === 'server' && t.serverId === serverId);
    if (first === -1) return;
    this.tabs = this.tabs.filter((t) => t.kind !== 'server' || t.serverId !== serverId);
    if (!this.tabs.some((t) => t.id === this.activeId)) {
      const next = this.tabs[first] ?? this.tabs[first - 1] ?? this.tabs[0];
      this.activeId = next.id;
    }
  }

  close(id: string): void {
    if (id === HOME_ID) return; // Home n'est pas fermable.
    const idx = this.tabs.findIndex((t) => t.id === id);
    if (idx === -1) return;
    this.tabs.splice(idx, 1);
    if (this.activeId === id) {
      const next = this.tabs[idx] ?? this.tabs[idx - 1] ?? this.tabs[0];
      this.activeId = next.id;
    }
  }

  /** Ferme tous les onglets serveur sauf `keepId` (et Home). */
  closeOthers(keepId: string): void {
    this.tabs = this.tabs.filter((t) => t.kind === 'home' || t.id === keepId);
    this.ensureActiveValid(keepId);
  }

  /** Ferme les onglets serveur situés à droite de `id`. */
  closeRight(id: string): void {
    const idx = this.tabs.findIndex((t) => t.id === id);
    if (idx === -1) return;
    this.tabs = this.tabs.filter((t, i) => t.kind === 'home' || i <= idx);
    this.ensureActiveValid(id);
  }

  /** Ferme les onglets serveur situés à gauche de `id` (Home reste). */
  closeLeft(id: string): void {
    const idx = this.tabs.findIndex((t) => t.id === id);
    if (idx === -1) return;
    this.tabs = this.tabs.filter((t, i) => t.kind === 'home' || i >= idx);
    this.ensureActiveValid(id);
  }

  /** Déplace un onglet serveur à la position `targetIndex` du tableau courant. */
  moveTo(id: string, targetIndex: number): void {
    const from = this.tabs.findIndex((t) => t.id === id);
    if (from === -1 || this.tabs[from].kind === 'home') return;
    const arr = [...this.tabs];
    const [moved] = arr.splice(from, 1);
    let idx = from < targetIndex ? targetIndex - 1 : targetIndex;
    idx = Math.max(1, Math.min(idx, arr.length)); // jamais avant Home
    arr.splice(idx, 0, moved);
    this.tabs = arr;
  }

  private ensureActiveValid(fallbackId: string): void {
    if (!this.tabs.some((t) => t.id === this.activeId)) {
      const exists = this.tabs.some((t) => t.id === fallbackId);
      this.activeId = exists ? fallbackId : HOME_ID;
    }
  }

  /**
   * Ferme les onglets serveur et garde les autres (Réglages, Copilote, Notifications) : au
   * changement de compte, les serveurs ouverts appartiennent à l'ancien compte.
   */
  closeServerTabs(): void {
    this.tabs = this.tabs.filter((t) => t.kind !== 'server');
    this.ensureActiveValid(HOME_ID);
  }

  /** Ferme tous les onglets serveur (ex. à la déconnexion). */
  reset(): void {
    this.tabs = [{ id: HOME_ID, kind: 'home' }];
    this.activeId = HOME_ID;
  }
}

export const tabs = new TabManager();
