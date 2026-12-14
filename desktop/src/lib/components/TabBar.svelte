<script lang="ts">
  import { tabs, viewMeta, type ServerTab, type Tab } from '#lib/tabs/tabs.svelte.ts';
  import {
    BIOMES,
    biomeVars,
    hasChosenBiome,
    serverBiome,
    setServerBiome,
    type BiomeKey,
  } from '#lib/servers/colors.svelte.ts';
  import { serverRuntime } from '#lib/servers/runtime.svelte.ts';
  import {
    availablePowerActions,
    isDisruptivePower,
    POWER_ICONS,
    powerBlocked,
    powerWarning,
  } from '#lib/servers/power.ts';
  import { knownServers } from '#lib/games/capabilities.svelte.ts';
  import { api, humanizeError } from '#lib/ipc.ts';
  import type { PowerAction } from '#lib/types.ts';
  import { runtimeMeta } from '#lib/status.ts';
  import { isCompactTabs } from '#lib/tabs/mode.svelte.ts';
  import { detachTab, isPointerOutsideWindow } from '#lib/windows.ts';
  import { t } from '#lib/i18n/index.ts';
  import Icon from './Icon.svelte';
  import BiomeBlock from './BiomeBlock.svelte';
  import BiomeLandscape from './BiomeLandscape.svelte';

  /**
   * Menu d'un serveur. `tab` : onglet visé par un clic droit (actions d'onglet en plus) ; `null`
   * depuis la tête du groupe (nom du serveur, chevron) : actions du serveur seulement.
   */
  type Menu = { x: number; y: number; serverId: number; serverName: string; tab: ServerTab | null };
  let menu = $state<Menu | null>(null);
  let ctxEl = $state<HTMLElement | undefined>();
  // Mode compact : onglets réduits aux icônes de vue (le nom du serveur reste en tête de groupe).
  const compact = $derived(isCompactTabs());

  /** Largeur du menu, pour le garder dans la fenêtre (sa hauteur est mesurée une fois affiché). */
  const MENU_W = 304;

  function openMenuAt(x: number, y: number, serverId: number, serverName: string, tab: ServerTab | null) {
    armed = null;
    powerBusy = null;
    powerError = null;
    menu = { x: Math.max(8, Math.min(x, window.innerWidth - MENU_W - 8)), y: Math.max(8, y), serverId, serverName, tab };
  }
  function openMenu(event: MouseEvent, tab: ServerTab) {
    event.preventDefault();
    openMenuAt(event.clientX, event.clientY, tab.serverId, tab.serverName, tab);
  }
  /** Menu du serveur depuis sa tête de groupe : sous le chevron, ou au point du clic droit. */
  function openServerMenu(event: MouseEvent, serverId: number, serverName: string, below: boolean) {
    event.preventDefault();
    if (below) {
      const r = (event.currentTarget as HTMLElement).getBoundingClientRect();
      openMenuAt(r.left, r.bottom + 4, serverId, serverName, null);
    } else {
      openMenuAt(event.clientX, event.clientY, serverId, serverName, null);
    }
  }
  function closeMenu() {
    menu = null;
  }
  // Une fois le menu affiché, le remonte s'il déborde en bas (sa hauteur dépend de son contenu).
  $effect(() => {
    if (!menu || !ctxEl) return;
    const maxY = window.innerHeight - ctxEl.offsetHeight - 8;
    if (menu.y > maxY) menu.y = Math.max(8, maxY);
  });

  // --- Actions rapides (alimentation) du menu ---
  // Une action qui interrompt le serveur se confirme d'un second clic : un menu se clique vite.
  let armed = $state<PowerAction | null>(null);
  let powerBusy = $state<PowerAction | null>(null);
  let powerError = $state<string | null>(null);

  async function power(serverId: number, action: PowerAction) {
    if (powerBusy) return;
    if (isDisruptivePower(action) && armed !== action) {
      armed = action;
      return;
    }
    armed = null;
    powerBusy = action;
    powerError = null;
    try {
      await api.powerAction(serverId, action);
      closeMenu();
    } catch (e) {
      powerError = humanizeError(e);
    } finally {
      powerBusy = null;
    }
  }
  function run(fn: () => void) {
    fn();
    closeMenu();
  }

  async function detach(tab: ServerTab) {
    await detachTab({ serverId: tab.serverId, serverName: tab.serverName, view: tab.view });
    tabs.close(tab.id);
  }

  // Réordonnancement + détachement par événements POINTEUR (le drag HTML5 est cassé
  // par l'intercepteur drag-drop natif de Tauri, requis par ailleurs pour le SFTP).
  let bar: HTMLElement;
  let drag = $state<{ id: string; startX: number; moved: boolean } | null>(null);
  let dropIndex = $state<number | null>(null);

  // Index À PLAT (dans `tabs.tabs`) : les Aperçus n'ont pas d'élément dans la barre, chaque onglet
  // dessiné porte donc son index dans `data-index`.
  function computeDropIndex(clientX: number): number {
    const els = Array.from(bar.querySelectorAll<HTMLElement>('.tab'));
    for (const el of els) {
      const r = el.getBoundingClientRect();
      if (clientX < r.left + r.width / 2) return Math.max(1, Number(el.dataset.index));
    }
    return tabs.tabs.length; // après le dernier onglet
  }

  function onPointerDown(event: PointerEvent, tab: Tab) {
    if (event.button !== 0) return; // clic gauche uniquement
    drag = { id: tab.id, startX: event.clientX, moved: false };
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  }

  function onPointerMove(event: PointerEvent) {
    if (!drag) return;
    const t = tabs.tabs.find((x) => x.id === drag!.id);
    if (!t || t.kind !== 'server') return; // Home non déplaçable
    if (!drag.moved && Math.abs(event.clientX - drag.startX) < 5) return; // seuil anti-clic
    drag.moved = true;
    dropIndex = computeDropIndex(event.clientX);
  }

  async function onPointerUp(event: PointerEvent, tab: Tab) {
    try {
      (event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
    } catch {
      /* capture déjà relâchée */
    }
    const d = drag;
    const di = dropIndex;
    drag = null;
    dropIndex = null;
    if (!d) return;
    if (!d.moved) {
      tabs.activate(tab.id); // simple clic
      return;
    }
    if (tab.kind === 'server') {
      if (await isPointerOutsideWindow(event.screenX, event.screenY)) await detach(tab);
      else if (di !== null) tabs.moveTo(d.id, di);
    }
  }

  // Regroupe les onglets ADJACENTS en blocs soudés (visuel seul ; l'ordre à plat est conservé,
  // donc drag/fermeture/détachement inchangés) :
  // - les onglets d'un même serveur forment un bloc teinté de son biome, derrière une tête
  //   (bloc du biome + nom) ; un onglet serveur seul forme un bloc d'un onglet ;
  // - les onglets de l'app qui se suivent (Accueil, MyBox, Réglages…) forment un bloc neutre.
  // Chaque entrée garde son index à plat (pour `drop-before`).
  type Entry = { tab: Tab; index: number };
  type Unit =
    | { type: 'neutral'; entries: Entry[] }
    | { type: 'group'; serverId: number; serverName: string; entries: { tab: ServerTab; index: number }[] };
  const units = $derived.by(() => {
    const out: Unit[] = [];
    tabs.tabs.forEach((tab, index) => {
      const last = out[out.length - 1];
      if (tab.kind === 'server') {
        if (last?.type === 'group' && last.serverId === tab.serverId) {
          last.entries.push({ tab, index });
        } else {
          out.push({ type: 'group', serverId: tab.serverId, serverName: tab.serverName, entries: [{ tab, index }] });
        }
        return;
      }
      if (last?.type === 'neutral') last.entries.push({ tab, index });
      else out.push({ type: 'neutral', entries: [{ tab, index }] });
    });
    return out;
  });

  /** Libellé d'un onglet (infobulle, nom accessible). */
  function tabTitle(tab: Tab): string {
    switch (tab.kind) {
      case 'server':
        return `${tab.serverName} · ${t(`view.${tab.view}`)}`;
      case 'settings':
        return t('settings.title');
      case 'copilot':
        return t('copilot.title');
      case 'notifications':
        return t('notifications.title');
      case 'myboxes':
        return t('mybox.title');
      case 'network':
        return t('network.title');
      default:
        return t('common.home');
    }
  }

  /** Icône et libellé des onglets neutres (hors serveur). */
  const NEUTRAL: Record<Exclude<Tab['kind'], 'server'>, { icon: string; key: string }> = {
    home: { icon: 'home', key: 'common.home' },
    settings: { icon: 'settings', key: 'settings.title' },
    copilot: { icon: 'activity', key: 'copilot.title' },
    notifications: { icon: 'bell', key: 'notifications.title' },
    myboxes: { icon: 'cpu', key: 'mybox.title' },
    network: { icon: 'network', key: 'network.title' },
  };

  function chooseBiome(serverId: number, key: BiomeKey | null) {
    run(() => setServerBiome(serverId, key));
  }
</script>

{#snippet tabEl(tab: Tab, index: number)}
  <div
    class="tab"
    data-index={index}
    class:active={tab.id === tabs.activeId}
    class:drop-before={drag?.moved && dropIndex === index}
    class:dragging={drag?.moved && drag?.id === tab.id}
  >
    <button
      class="tab-main"
      class:noclose={tab.kind === 'home'}
      role="tab"
      aria-selected={tab.id === tabs.activeId}
      aria-label={tabTitle(tab)}
      onpointerdown={(e) => onPointerDown(e, tab)}
      onpointermove={onPointerMove}
      onpointerup={(e) => void onPointerUp(e, tab)}
      oncontextmenu={(e) => {
        if (tab.kind === 'server') openMenu(e, tab);
      }}
      title={tabTitle(tab)}
    >
      {#if tab.kind === 'server'}
        <span class="glyph"><Icon name={viewMeta(tab.view).icon} size={15} stroke={2} /></span>
        {#if !compact}<span class="name">{t(`view.${tab.view}`)}</span>{/if}
      {:else}
        {@const n = NEUTRAL[tab.kind]}
        <span class="glyph"><Icon name={n.icon} size={15} stroke={2} /></span>
        <!-- Accueil : icône seule (onglet permanent, toujours en tête). -->
        {#if !compact && tab.kind !== 'home'}<span class="name">{t(n.key)}</span>{/if}
      {/if}
    </button>
    {#if tab.kind !== 'home'}
      <button class="tab-close" title={t('tab.close')} aria-label={t('tab.close')} onclick={() => tabs.close(tab.id)}
        >×</button
      >
    {/if}
  </div>
{/snippet}

<div class="tabbar" role="tablist" bind:this={bar}>
  {#each units as unit (`${unit.type === 'group' ? 'g' : 'n'}${unit.entries[0].tab.id}`)}
    {#if unit.type === 'group'}
      {@const b = serverBiome(unit.serverId)}
      {@const grt = serverRuntime(unit.serverId)}
      <!-- L'Aperçu n'a pas d'onglet : la tête du groupe l'ouvre et s'allume quand il est affiché. -->
      {@const overview = unit.entries.find((e) => e.tab.view === 'overview')}
      {@const pages = unit.entries.filter((e) => e.tab.view !== 'overview')}
      {@const onOverview = overview !== undefined && overview.tab.id === tabs.activeId}
      <div class="tgroup biome" style={biomeVars(b)}>
        <div class="ghead" class:active={onOverview} class:solo={pages.length === 0}>
          <button
            class="gname"
            role="tab"
            aria-selected={onOverview}
            title={`${unit.serverName} · ${t('view.overview')}`}
            onclick={() => tabs.focusOrOpen(unit.serverId, unit.serverName, 'overview')}
            oncontextmenu={(e) => openServerMenu(e, unit.serverId, unit.serverName, false)}
          >
            <span class="gblock">
              <BiomeBlock biome={b} size={14} />
              <span
                class="sbadge"
                style="--sc: {grt ? runtimeMeta(grt).color : 'var(--state-offline)'}"
                title={t(`status.${grt ? runtimeMeta(grt).key : 'offline'}`)}
              ></span>
            </span>
            <span class="gtext">{unit.serverName}</span>
          </button>
          <button
            class="gcaret"
            aria-label={t('tab.menu', { name: unit.serverName })}
            title={t('tab.menu', { name: unit.serverName })}
            onclick={(e) => openServerMenu(e, unit.serverId, unit.serverName, true)}>▾</button
          >
          <!-- Aperçu seul (aucune autre page ouverte) : la tête porte la fermeture du serveur. -->
          {#if pages.length === 0}
            <button
              class="tab-close"
              title={t('tab.closeServer')}
              aria-label={t('tab.closeServer')}
              onclick={() => tabs.closeServer(unit.serverId)}>×</button
            >
          {/if}
        </div>
        {#each pages as e (e.tab.id)}
          {@render tabEl(e.tab, e.index)}
        {/each}
      </div>
    {:else}
      <div class="tgroup neutral">
        {#each unit.entries as e (e.tab.id)}
          {@render tabEl(e.tab, e.index)}
        {/each}
      </div>
    {/if}
  {/each}
  {#if drag?.moved && dropIndex === tabs.tabs.length}
    <span class="drop-end"></span>
  {/if}
</div>

{#if menu}
  {@const m = menu}
  {@const current = serverBiome(m.serverId)}
  {@const chosen = hasChosenBiome(m.serverId)}
  {@const item = knownServers().find((s) => s.id === m.serverId)}
  {@const blocked = item !== undefined && powerBlocked(item.status)}
  {@const warning = armed
    ? powerWarning(armed, { restartWarning: item?.restart_warning, stopWarning: item?.stop_warning })
    : null}
  <button class="backdrop" aria-label={t('common.close')} onclick={closeMenu}></button>
  <div class="ctx" style="left: {m.x}px; top: {m.y}px" role="menu" bind:this={ctxEl}>
    {#if m.tab}
      {@const mt = m.tab}
      <button class="citem" onclick={() => run(() => tabs.close(mt.id))}>{t('tab.close')}</button>
      <button class="citem" onclick={() => run(() => tabs.closeOthers(mt.id))}>{t('tab.closeOthers')}</button>
      <button class="citem" onclick={() => run(() => tabs.closeRight(mt.id))}>{t('tab.closeRight')}</button>
      <button class="citem" onclick={() => run(() => tabs.closeLeft(mt.id))}>{t('tab.closeLeft')}</button>
      <div class="csep"></div>
      <button class="citem" onclick={() => { closeMenu(); void detach(mt); }}>{t('tab.detach')}</button>
    {/if}
    <button class="citem" onclick={() => run(() => tabs.closeServer(m.serverId))}>{t('tab.closeServer')}</button>
    <div class="csep"></div>
    <!-- Actions rapides : mêmes actions et garde-fous que les boutons des vues et la palette. -->
    <div class="clabel"><span>{t('tab.quickActions')}</span></div>
    <div class="powers" role="group" aria-label={t('tab.quickActions')}>
      {#each availablePowerActions(serverRuntime(m.serverId)) as action (action)}
        <button
          class="pitem"
          class:danger={action === 'kill'}
          class:armed={armed === action}
          disabled={blocked || powerBusy !== null}
          onclick={() => void power(m.serverId, action)}
        >
          {#if powerBusy === action}<span class="spinner"></span>{:else}<Icon name={POWER_ICONS[action]} size={14} />{/if}
          <span>{armed === action ? t('tab.powerConfirm', { action: t(`power.${action}`) }) : t(`power.${action}`)}</span>
        </button>
      {/each}
    </div>
    {#if warning}<p class="cnote">{warning}</p>{/if}
    {#if blocked}<p class="cnote">{t('tab.powerBlocked')}</p>{/if}
    {#if powerError}<p class="cnote err">{powerError}</p>{/if}
    <div class="csep"></div>
    <div class="clabel">
      <span>{t('tab.biome')}</span>
      {#if chosen}
        <button class="cauto" title={t('tab.biomeAutoHint')} onclick={() => chooseBiome(m.serverId, null)}>
          {t('tab.biomeAuto')}
        </button>
      {/if}
    </div>
    <div class="biomes" role="group" aria-label={t('tab.biome')}>
      {#each BIOMES as bio (bio.key)}
        <button
          class="bcard"
          class:sel={current.key === bio.key}
          style="--sel: {bio.accent}; --sel-l: {bio.accentLight}"
          aria-pressed={current.key === bio.key}
          onclick={() => chooseBiome(m.serverId, bio.key)}
        >
          <BiomeLandscape biome={bio} seed={m.serverId} height={36} pixel={3} />
          <span class="bname">{t(`biome.${bio.key}`)}</span>
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  .tabbar {
    display: flex;
    align-items: flex-end;
    gap: 8px;
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tabbar::-webkit-scrollbar {
    display: none;
  }

  /* --- Blocs soudés : un bloc par serveur, teinté de son biome avec un liseré en haut ; ses
     onglets y sont accolés. Les onglets de l'app forment un bloc neutre. --- */
  .tgroup {
    display: flex;
    align-items: stretch;
    height: 38px;
    flex: 0 0 auto;
    border-radius: var(--radius-tab) var(--radius-tab) 0 0;
    background: color-mix(in srgb, var(--accent) 15%, var(--chrome));
    box-shadow: inset 0 2px 0 var(--accent);
  }
  .tgroup.neutral {
    background: var(--inset);
    box-shadow: inset 0 2px 0 var(--tab-neutral);
  }

  /* --- Onglet dans son bloc : transparent ; l'actif découpe le bloc et se fond dans la page --- */
  .tab {
    display: flex;
    align-items: center;
    max-width: 220px;
    flex: 0 0 auto;
    position: relative;
  }
  .tab.active {
    background: var(--bg);
    margin-top: 2px;
    border-radius: calc(var(--radius-tab) - 2px) calc(var(--radius-tab) - 2px) 0 0;
  }
  /* Filet entre deux onglets inactifs voisins. */
  .tab:not(.active) + .tab:not(.active)::after {
    content: '';
    position: absolute;
    left: 0;
    top: 11px;
    bottom: 11px;
    width: 1px;
    background: color-mix(in srgb, var(--accent) 40%, transparent);
  }
  .tgroup.neutral .tab:not(.active) + .tab:not(.active)::after {
    background: var(--border-strong);
  }
  .tab.drop-before::before {
    content: '';
    position: absolute;
    left: -3px;
    top: 6px;
    bottom: 6px;
    width: 2px;
    border-radius: 2px;
    background: var(--brand-primary);
    z-index: 2;
  }
  .drop-end {
    width: 2px;
    height: 24px;
    margin: 0 2px 6px;
    border-radius: 2px;
    background: var(--brand-primary);
    flex: none;
  }
  .tab-main {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 100%;
    background: none;
    border: none;
    cursor: pointer;
    font: inherit;
    font-weight: 800;
    font-size: 13.5px;
    color: var(--text-muted);
    padding: 0 4px 0 12px;
    min-width: 0;
    user-select: none;
    touch-action: none;
  }
  /* Onglet sans bouton fermer (Accueil) : padding droit symétrique. */
  .tab-main.noclose {
    padding-right: 12px;
  }
  .tab-main:hover,
  .tab.active .tab-main {
    color: var(--text);
  }
  .tab.dragging {
    opacity: 0.55;
  }
  .glyph {
    display: inline-flex;
    align-items: center;
    flex: none;
  }
  .name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tab-close {
    background: none;
    border: none;
    color: var(--text-dim);
    cursor: pointer;
    font: inherit;
    font-size: 15px;
    line-height: 1;
    padding: 4px 10px 4px 5px;
    border-radius: 6px;
  }
  .tab-close:hover {
    color: var(--text);
  }

  /* --- Tête de bloc : bloc du biome + nom du serveur, puis le chevron du menu --- */
  .ghead {
    display: flex;
    align-items: center;
    padding: 2px 4px 0 6px;
  }
  /* Aperçu affiché : la page commence par le paysage du biome (sombre dans les deux thèmes) ; la
     tête du groupe prend la couleur de son ciel pour s'y fondre, comme un onglet actif. */
  .ghead.active {
    background: var(--b-soft);
    margin-top: 2px;
    padding-top: 0;
    border-radius: calc(var(--radius-tab) - 2px) calc(var(--radius-tab) - 2px) 0 0;
  }
  .ghead.active .gname,
  .ghead.active .gcaret,
  .ghead.active .tab-close {
    color: #f1f5f3;
  }
  .ghead.solo {
    padding-right: 0;
  }
  .gname {
    display: flex;
    align-items: center;
    gap: 7px;
    max-width: 170px;
    background: none;
    border: none;
    cursor: pointer;
    font: inherit;
    font-weight: 900;
    font-size: 13.5px;
    color: var(--accent);
    padding: 3px 2px 3px 4px;
    border-radius: 6px;
  }
  .gname:hover {
    background: var(--hover);
  }
  .gblock {
    position: relative;
    display: inline-flex;
    flex: none;
  }
  /* Pastille d'état d'exécution du serveur (une seule fois pour tout le groupe). */
  .sbadge {
    position: absolute;
    right: -3px;
    bottom: -3px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--sc);
    box-shadow: 0 0 0 1.5px var(--chrome);
  }
  .gtext {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .gcaret {
    background: none;
    border: none;
    cursor: pointer;
    font: inherit;
    font-size: 10px;
    color: var(--accent);
    opacity: 0.8;
    padding: 4px 5px;
    border-radius: 6px;
  }
  .gcaret:hover {
    opacity: 1;
    background: var(--hover);
  }

  /* --- Menu contextuel --- */
  .backdrop {
    position: fixed;
    inset: 0;
    background: none;
    border: none;
    z-index: 40;
    cursor: default;
  }
  .ctx {
    position: fixed;
    z-index: 41;
    width: 304px;
    max-height: calc(100vh - 16px);
    overflow-y: auto;
    background: var(--elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    padding: 5px;
    display: flex;
    flex-direction: column;
  }
  .citem {
    text-align: left;
    background: none;
    border: none;
    cursor: pointer;
    font: inherit;
    color: var(--text);
    padding: 7px 11px;
    border-radius: 7px;
  }
  .citem:hover {
    background: var(--hover);
  }
  .csep {
    height: 1px;
    background: var(--border);
    margin: 5px 0;
  }
  .clabel {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12px;
    font-weight: 800;
    color: var(--text-muted);
    padding: 4px 11px;
  }
  .cauto {
    background: none;
    border: none;
    cursor: pointer;
    font: inherit;
    font-size: 12px;
    color: var(--brand-primary);
    padding: 0;
  }
  .cauto:hover {
    text-decoration: underline;
  }
  /* Actions rapides : grille de boutons compacts (icône + libellé). */
  .powers {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 4px;
    padding: 2px 6px 4px;
  }
  .pitem {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    background: none;
    border: 1px solid var(--border);
    border-radius: 7px;
    cursor: pointer;
    font: inherit;
    font-size: 12.5px;
    font-weight: 700;
    color: var(--text);
    padding: 6px 9px;
    text-align: left;
  }
  .pitem span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pitem:hover:not(:disabled) {
    background: var(--hover);
  }
  .pitem:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .pitem.danger {
    color: var(--state-danger);
  }
  /* Armée (second clic pour confirmer) : rouge plein, comme les actions destructives ailleurs. */
  .pitem.armed {
    background: var(--danger-bg);
    border-color: var(--danger-bg);
    color: var(--danger-ink);
  }
  .pitem .spinner {
    width: 12px;
    height: 12px;
  }
  .cnote {
    margin: 2px 11px 4px;
    font-size: 12px;
    line-height: 1.4;
    color: var(--text-muted);
  }
  .cnote.err {
    color: var(--state-danger);
  }
  .biomes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
    padding: 4px 6px 6px;
  }
  /* Choix de biome : mini-paysage + nom ; la sélection prend l'accent du biome. */
  .bcard {
    display: flex;
    flex-direction: column;
    padding: 0;
    border-radius: 10px;
    overflow: hidden;
    border: 2px solid var(--border-strong);
    background: var(--surface);
    cursor: pointer;
    font: inherit;
    text-align: left;
  }
  .bcard:hover {
    border-color: var(--text-dim);
  }
  .bcard.sel {
    border-color: var(--sel);
  }
  :global(:root[data-theme='light']) .bcard.sel {
    border-color: var(--sel-l);
  }
  .bname {
    padding: 4px 7px 5px;
    font-size: 12px;
    font-weight: 800;
    color: var(--text);
  }
</style>
