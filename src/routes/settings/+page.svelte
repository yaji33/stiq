<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { COLORS, resolveColor, tone, type ColorName } from "$lib/theme/colors";
  import { THEMES, resolveTheme, type ThemeName } from "$lib/theme/registry";
  import { playSnap, setSound } from "$lib/utils/sound";
  import { tooltip } from "$lib/utils/tooltip";
  import Button from "$lib/components/ui/Button.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import Problem from "$lib/components/settings/Problem.svelte";
  import Row from "$lib/components/settings/Row.svelte";
  import Section from "$lib/components/settings/Section.svelte";
  import * as api from "$lib/api/tauri";

  const DEFAULT_SHORTCUT = "Ctrl+Alt+N";

  const SPECIAL_KEYS: Record<string, string> = {
    Space: "Space",
    Enter: "Enter",
    Tab: "Tab",
    Backspace: "Backspace",
    Insert: "Insert",
    Delete: "Delete",
    Home: "Home",
    End: "End",
    PageUp: "PageUp",
    PageDown: "PageDown",
    ArrowUp: "Up",
    ArrowDown: "Down",
    ArrowLeft: "Left",
    ArrowRight: "Right",
    Minus: "Minus",
    Equal: "Equal",
    BracketLeft: "BracketLeft",
    BracketRight: "BracketRight",
    Backslash: "Backslash",
    Semicolon: "Semicolon",
    Quote: "Quote",
    Comma: "Comma",
    Period: "Period",
    Slash: "Slash",
    Backquote: "Backquote",
  };

  let defaultColor = $state<ColorName>("butter");
  let defaultTheme = $state<ThemeName>("classic");
  let fontSize = $state(15);
  let alwaysOnTop = $state(false);
  let animations = $state(true);
  let launchAtLogin = $state(false);
  let checkUpdates = $state(true);
  let sounds = $state(true);
  let update = $state<api.UpdateStatus | null>(null);
  let updatePhase = $state<"idle" | "checking" | "installing">("idle");
  let updatePercent = $state<number | null>(null);
  let upToDate = $state(false);
  type ShortcutId = "new" | "toggle";
  let shortcuts = $state<Record<ShortcutId, string>>({ new: DEFAULT_SHORTCUT, toggle: "" });
  let recordingTarget = $state<ShortcutId | null>(null);
  // One message per control, so each shows up right where it happened.
  let errors = $state<Record<string, string>>({});
  let loaded = $state(false);
  let fontSaveTimer: ReturnType<typeof setTimeout> | undefined;
  let upToDateTimer: ReturnType<typeof setTimeout> | undefined;
  let trash = $state<api.TrashItem[]>([]);
  let confirmingEmpty = $state(false);
  let busyEmpty = $state(false);
  let confirmingPurge = $state<string | null>(null);
  let emptyConfirmTimer: ReturnType<typeof setTimeout> | undefined;
  let purgeConfirmTimer: ReturnType<typeof setTimeout> | undefined;

  const SHORTCUT_ROWS: { id: ShortcutId; title: string; hint?: string; fallback: string }[] = [
    { id: "new", title: "New note", fallback: DEFAULT_SHORTCUT },
    { id: "toggle", title: "Show or hide notes", hint: "Edge stickers stay put", fallback: "" },
  ];

  const PRO_EXTRAS = [
    "15 more themes",
    "32 more stickers, or upload your own",
    "Pin notes to an app or browser tab",
    "Paste images into notes",
    "Search all notes with Quick Switcher",
    "Export notes as Markdown",
  ];

  const previewPalette = $derived(COLORS[defaultColor]);
  const trashSummary = $derived(
    trash.length === 0 ? "Empty" : `${trash.length} ${trash.length === 1 ? "note" : "notes"}`,
  );
  const installText = $derived(
    updatePercent === null || updatePercent >= 100 ? "Installing…" : `Downloading… ${updatePercent}%`,
  );

  // A double-click must not both ask and confirm.
  let askedAt = 0;
  const tooSoon = () => performance.now() - askedAt < 400;

  function clearError(where: string) {
    if (errors[where]) errors[where] = "";
  }

  function messageOf(err: unknown, fallback: string): string {
    return typeof err === "string" && err ? err : fallback;
  }

  function formatRelativeTime(ms: number): string {
    const diffSec = Math.max(0, Math.floor((Date.now() - ms) / 1000));
    if (diffSec < 60) return "Just now";
    const diffMin = Math.floor(diffSec / 60);
    if (diffMin < 60) return `${diffMin}m ago`;
    const diffHr = Math.floor(diffMin / 60);
    if (diffHr < 24) return `${diffHr}h ago`;
    const diffDay = Math.floor(diffHr / 24);
    return `${diffDay}d ago`;
  }

  function notePreviewTitle(raw: string): string {
    return (
      raw
        .split(/\r?\n/)
        .map((line) => line.trim())
        .find((line) => line.length > 0) ?? "Untitled note"
    );
  }

  async function refreshTrash() {
    try {
      trash = await api.listTrash();
    } catch {
      trash = [];
    }
  }

  async function handleRestore(id: string) {
    clearError("trash");
    try {
      await api.restoreTrashNote(id);
    } catch {
      errors.trash = "Couldn't restore that note.";
    }
    await refreshTrash();
  }

  async function handlePurge(id: string) {
    if (confirmingPurge === id && tooSoon()) return;
    clearTimeout(purgeConfirmTimer);
    if (confirmingPurge !== id) {
      confirmingPurge = id;
      askedAt = performance.now();
      purgeConfirmTimer = setTimeout(() => (confirmingPurge = null), 3000);
      return;
    }
    confirmingPurge = null;
    clearError("trash");
    try {
      await api.purgeTrashNote(id);
    } catch {
      errors.trash = "Couldn't delete that note.";
    }
    await refreshTrash();
  }

  async function handleEmptyTrash() {
    if (confirmingEmpty && tooSoon()) return;
    clearTimeout(emptyConfirmTimer);
    if (!confirmingEmpty) {
      confirmingEmpty = true;
      askedAt = performance.now();
      emptyConfirmTimer = setTimeout(() => (confirmingEmpty = false), 3000);
      return;
    }
    confirmingEmpty = false;
    busyEmpty = true;
    clearError("trash");
    try {
      await api.emptyTrash();
    } catch {
      errors.trash = "Couldn't empty the trash.";
    } finally {
      busyEmpty = false;
    }
    await refreshTrash();
  }

  onMount(() => {
    let unlisten: (() => void) | undefined;
    let unlistenUpdate: (() => void) | undefined;
    let unlistenProgress: (() => void) | undefined;
    let unlistenTrash: (() => void) | undefined;

    (async () => {
      const s = await api.getSettings();
      defaultColor = resolveColor(s.default_color);
      defaultTheme = resolveTheme(s.default_theme);
      fontSize = s.font_size;
      alwaysOnTop = s.always_on_top;
      animations = s.animations;
      launchAtLogin = s.launch_at_login;
      checkUpdates = s.check_updates;
      sounds = s.sounds;
      setSound(sounds);
      update = await api.updateStatus().catch(() => null);
      shortcuts.new = s.new_note_shortcut || DEFAULT_SHORTCUT;
      shortcuts.toggle = s.toggle_notes_shortcut;
      await refreshTrash();
      loaded = true;

      unlisten = await listen<api.Settings>("settings-changed", (event) => {
        launchAtLogin = event.payload.launch_at_login;
        if (event.payload.new_note_shortcut) {
          shortcuts.new = event.payload.new_note_shortcut;
        }
        shortcuts.toggle = event.payload.toggle_notes_shortcut;
      });
      unlistenUpdate = await listen<api.UpdateStatus>("update-status", (event) => {
        update = event.payload;
        if (updatePhase === "idle") clearError("update");
      });
      unlistenProgress = await listen<number | null>("update-progress", (event) => {
        updatePercent = event.payload;
      });
      unlistenTrash = await listen("trash-changed", () => {
        refreshTrash();
      });
    })();

    return () => {
      clearTimeout(fontSaveTimer);
      clearTimeout(upToDateTimer);
      clearTimeout(emptyConfirmTimer);
      clearTimeout(purgeConfirmTimer);
      unlisten?.();
      unlistenUpdate?.();
      unlistenProgress?.();
      unlistenTrash?.();
    };
  });

  async function checkForUpdate() {
    if (updatePhase !== "idle") return;
    updatePhase = "checking";
    upToDate = false;
    clearTimeout(upToDateTimer);
    clearError("update");
    try {
      update = await api.checkForUpdate();
      if (!update.available) {
        upToDate = true;
        upToDateTimer = setTimeout(() => (upToDate = false), 4000);
      }
    } catch {
      errors.update = "Couldn't check. Are you online?";
    } finally {
      updatePhase = "idle";
    }
  }

  async function installUpdate() {
    if (updatePhase !== "idle") return;
    updatePhase = "installing";
    updatePercent = null;
    clearError("update");
    try {
      await api.installUpdate();
    } catch {
      errors.update = "Update failed. Nothing changed, so you can try again.";
      updatePhase = "idle";
    }
  }

  function scheduleFontSave() {
    clearTimeout(fontSaveTimer);
    fontSaveTimer = setTimeout(() => {
      fontSaveTimer = undefined;
      save("font");
    }, 150);
  }

  function flushFontSave() {
    if (fontSaveTimer) {
      clearTimeout(fontSaveTimer);
      fontSaveTimer = undefined;
      save("font");
    }
  }

  function pickColor(name: ColorName) {
    defaultColor = name;
    save("look");
  }

  async function flip(
    which: "alwaysOnTop" | "animations" | "sounds" | "launchAtLogin" | "checkUpdates",
    on: boolean,
  ) {
    const set = (v: boolean) => {
      if (which === "alwaysOnTop") alwaysOnTop = v;
      else if (which === "animations") animations = v;
      else if (which === "sounds") sounds = v;
      else if (which === "launchAtLogin") launchAtLogin = v;
      else checkUpdates = v;
    };
    set(on);
    if (!(await save(which))) set(!on);
  }

  async function flipSounds(on: boolean) {
    await flip("sounds", on);
    setSound(sounds);
    void playSnap();
  }

  /** Saves everything; a failure is reported at the control named by `where`. */
  async function save(where: string): Promise<boolean> {
    if (!loaded) return false;
    clearError(where);
    try {
      await api.setSettings({
        default_color: defaultColor,
        default_theme: defaultTheme,
        font_size: fontSize,
        always_on_top: alwaysOnTop,
        animations,
        launch_at_login: launchAtLogin,
        new_note_shortcut: shortcuts.new,
        toggle_notes_shortcut: shortcuts.toggle,
        check_updates: checkUpdates,
        sounds,
      });
      return true;
    } catch (err) {
      errors[where] = messageOf(err, "Couldn't save. Try again.");
      return false;
    }
  }

  function codeToKey(code: string): string | null {
    const letter = /^Key([A-Z])$/.exec(code);
    if (letter) return letter[1];
    const digit = /^Digit([0-9])$/.exec(code);
    if (digit) return digit[1];
    const fnKey = /^F([1-9]|1[0-2])$/.exec(code);
    if (fnKey) return `F${fnKey[1]}`;
    return SPECIAL_KEYS[code] ?? null;
  }

  async function onKeyDown(e: KeyboardEvent) {
    if (!recordingTarget) return;
    e.preventDefault();
    e.stopPropagation();

    if (e.key === "Escape") {
      stopRecording();
      return;
    }
    if (["Control", "Alt", "AltGraph", "Shift", "Meta"].includes(e.key)) return;

    if (!e.ctrlKey && !e.altKey && !e.metaKey) {
      errors[recordingTarget] = "Add Ctrl, Alt or Win.";
      return;
    }

    const mods: string[] = [];
    if (e.ctrlKey) mods.push("Ctrl");
    if (e.altKey) mods.push("Alt");
    if (e.shiftKey) mods.push("Shift");
    if (e.metaKey) mods.push("Super");

    const key = codeToKey(e.code);
    if (!key) {
      errors[recordingTarget] = "That key can't be used.";
      return;
    }

    if (
      e.ctrlKey &&
      !e.altKey &&
      !e.shiftKey &&
      !e.metaKey &&
      ["C", "V", "X", "Z", "A", "S"].includes(key)
    ) {
      errors[recordingTarget] = `Ctrl+${key} is already used for editing.`;
      return;
    }

    const combo = [...mods, key].join("+");
    await setShortcut(recordingTarget, combo);
  }

  async function setShortcut(target: ShortcutId, combo: string) {
    const prev = shortcuts[target];
    recordingTarget = null;
    shortcuts[target] = combo;
    if (!(await save(target))) shortcuts[target] = prev;
  }

  function toggleRecording(id: ShortcutId) {
    const again = recordingTarget === id;
    stopRecording();
    clearError(id);
    if (!again) recordingTarget = id;
  }

  function stopRecording() {
    if (!recordingTarget) return;
    clearError(recordingTarget);
    recordingTarget = null;
  }

  function onWindowMouseDown(e: MouseEvent) {
    if ((e.target as HTMLElement | null)?.closest("[data-shortcut-recorder]")) return;
    stopRecording();
  }
</script>

<svelte:window onkeydown={onKeyDown} onmousedown={onWindowMouseDown} onblur={stopRecording} />

<main
  class="settings-scroll flex h-screen flex-col gap-5 overflow-y-auto bg-zinc-950 p-4 pb-6 text-zinc-100 select-none"
>
  <h1 class="sr-only">Stiq Settings</h1>

  {#if update?.available}
    <section class="rounded-xl border border-[#F5C84B]/40 bg-[#F5C84B]/8 px-4 py-3">
      <div class="flex items-center justify-between gap-4">
        <div class="min-w-0">
          <h2 class="text-[13px] leading-5 font-medium text-zinc-50">Stiq {update.available} is ready</h2>
          <p class="text-xs text-zinc-300" aria-live="polite">
            {updatePhase === "installing" ? installText : "Stiq will reopen by itself."}
          </p>
        </div>
        <Button variant="primary" busy={updatePhase === "installing"} onclick={installUpdate}>
          Update
        </Button>
      </div>
      {#if update.notes && updatePhase !== "installing"}
        <p class="mt-2 text-xs leading-relaxed whitespace-pre-line text-zinc-400">{update.notes}</p>
      {/if}
      {#if errors.update}<Problem text={errors.update} />{/if}
    </section>
  {/if}

  <Section title="New notes">
    <div class="flex items-start justify-between gap-4 px-4 py-3">
      <div class="min-w-0">
        <div class="flex items-baseline gap-2 text-[13px] leading-5">
          <span class="text-zinc-100">Color</span>
          <span class="truncate text-xs text-zinc-400">{COLORS[defaultColor].label}</span>
        </div>
        <div class="mt-2 grid w-max grid-cols-8 gap-1.5" role="radiogroup" aria-label="Color">
          {#each Object.entries(COLORS) as [key, pal] (key)}
            <button
              type="button"
              role="radio"
              aria-checked={defaultColor === key}
              aria-label={pal.label}
              use:tooltip={pal.label}
              onclick={() => pickColor(key as ColorName)}
              class="size-5.5 cursor-pointer rounded-full transition-transform outline-none focus-visible:ring-2 focus-visible:ring-[#F5C84B] focus-visible:ring-offset-2 focus-visible:ring-offset-zinc-900 active:scale-95 {defaultColor ===
              key
                ? 'ring-2 ring-zinc-50 ring-offset-2 ring-offset-zinc-900'
                : 'ring-1 ring-white/15 hover:scale-110'}"
              style:background={`linear-gradient(135deg, ${pal.body} 50%, ${pal.bar} 50%)`}
            ></button>
          {/each}
        </div>
      </div>
      <div
        class="preview shrink-0"
        aria-hidden="true"
        style:--c-body={previewPalette.body}
        style:--c-bar={previewPalette.bar}
        style:--c-ink={previewPalette.ink}
      >
        <div
          class="note mini"
          data-theme={defaultTheme}
          data-tone={tone(defaultColor)}
          data-ref="0042"
          style:--font-size={`${fontSize}px`}
        >
          <div class="bar"></div>
          <div class="body">Groceries{"\n"}– oat milk{"\n"}– lemons</div>
        </div>
      </div>
    </div>

    <Row title="Theme" error={errors.look}>
      <div class="relative w-44">
        <select
          bind:value={defaultTheme}
          onchange={() => save("look")}
          aria-label="Theme"
          class="h-7 w-full cursor-pointer appearance-none rounded-md border border-zinc-700 bg-zinc-800 pr-7 pl-2.5 text-xs text-zinc-100 transition-colors outline-none hover:border-zinc-600 hover:bg-zinc-700 focus-visible:ring-2 focus-visible:ring-[#F5C84B] focus-visible:ring-offset-2 focus-visible:ring-offset-zinc-900"
        >
          {#each Object.entries(THEMES) as [key, spec] (key)}
            <option class="bg-zinc-900 text-zinc-100" value={key}>{spec.label}</option>
          {/each}
        </select>
        <span class="pointer-events-none absolute inset-y-0 right-2 flex items-center text-zinc-400">
          <Icon name="chevron-down" size={14} />
        </span>
      </div>
    </Row>
  </Section>

  <Section title="All notes">
    <Row title="Text size" error={errors.font}>
      <div class="flex items-center gap-3">
        <input
          type="range"
          min="12"
          max="22"
          step="1"
          aria-label="Text size"
          aria-valuetext={`${fontSize} pixels`}
          bind:value={fontSize}
          oninput={scheduleFontSave}
          onchange={flushFontSave}
          class="w-36 cursor-pointer accent-[#F5C84B]"
        />
        <span class="w-8 text-right text-xs text-zinc-300 tabular-nums">{fontSize}px</span>
      </div>
    </Row>
    <Row title="Always on top" error={errors.alwaysOnTop}>
      <Switch label="Always on top" checked={alwaysOnTop} onchange={(v) => flip("alwaysOnTop", v)} />
    </Row>
    <Row title="Animations" error={errors.animations}>
      <Switch label="Animations" checked={animations} onchange={(v) => flip("animations", v)} />
    </Row>
    <Row title="Sound" hint="For docking, opening and pulling notes away" error={errors.sounds}>
      <Switch label="Sound" checked={sounds} onchange={flipSounds} />
    </Row>
  </Section>

  <Section title="Shortcuts">
    {#each SHORTCUT_ROWS as row (row.id)}
      {@const value = shortcuts[row.id]}
      {@const recording = recordingTarget === row.id}
      <Row title={row.title} hint={row.hint} error={errors[row.id]}>
        <div class="flex items-center gap-1" data-shortcut-recorder>
          {#if value !== row.fallback && !recording}
            <button
              type="button"
              onclick={() => setShortcut(row.id, row.fallback)}
              aria-label={`${row.fallback ? "Reset" : "Turn off"} ${row.title} shortcut`}
              use:tooltip={row.fallback ? "Reset" : "Turn off"}
              class="flex size-7 cursor-pointer items-center justify-center rounded-md text-zinc-400 transition-colors outline-none hover:bg-zinc-800 hover:text-zinc-100 focus-visible:ring-2 focus-visible:ring-[#F5C84B]"
            >
              <Icon name={row.fallback ? "rotate-ccw" : "close"} size={13} />
            </button>
          {/if}
          <button
            type="button"
            aria-label={recording
              ? "Press the new keys, or Escape to cancel"
              : value
                ? `${row.title} shortcut: ${value}. Change`
                : `Set ${row.title} shortcut`}
            onclick={() => toggleRecording(row.id)}
            class="flex h-7 min-w-30 cursor-pointer items-center justify-center gap-1 rounded-md border px-2 text-xs transition-colors outline-none focus-visible:ring-2 focus-visible:ring-[#F5C84B] focus-visible:ring-offset-2 focus-visible:ring-offset-zinc-900 {recording
              ? 'border-[#F5C84B] bg-[#F5C84B]/10 text-[#ffdf85]'
              : 'border-zinc-700 bg-zinc-800 text-zinc-100 hover:border-zinc-600 hover:bg-zinc-700'}"
          >
            {#if recording}
              Press keys…
            {:else}
              {#each value.split("+").filter(Boolean) as key, i (i)}
                <kbd class="rounded bg-zinc-950/60 px-1.5 py-0.5 font-sans text-[11px] leading-none">{key}</kbd>
              {:else}
                Set
              {/each}
            {/if}
          </button>
        </div>
      </Row>
    {/each}
  </Section>

  <Section title="Trash">
    <Row title="Deleted notes" hint={trashSummary} error={errors.trash}>
      {#if trash.length > 0}
        <Button variant={confirmingEmpty ? "danger" : "secondary"} busy={busyEmpty} onclick={handleEmptyTrash}>
          {confirmingEmpty ? "Delete all?" : "Empty"}
        </Button>
      {/if}
    </Row>
    {#if trash.length > 0}
      <ul class="settings-scroll max-h-52 divide-y divide-zinc-800 overflow-y-auto">
        {#each trash as item (item.id)}
          {@const itemColor = COLORS[resolveColor(item.color)]}
          <li class="flex items-center gap-3 px-4 py-2">
            <span
              class="size-2.5 shrink-0 rounded-full ring-1 ring-white/20"
              style:background={itemColor.bar}
              aria-hidden="true"
            ></span>
            <div class="min-w-0 flex-1">
              <div class="truncate text-xs text-zinc-100">{notePreviewTitle(item.text)}</div>
              <div class="text-[11px] text-zinc-400">{formatRelativeTime(item.deleted_at_ms)}</div>
            </div>
            <div class="flex shrink-0 items-center gap-1">
              {#if confirmingPurge === item.id}
                <Button variant="danger" onclick={() => handlePurge(item.id)}>Delete?</Button>
              {:else}
                <button
                  type="button"
                  onclick={() => handleRestore(item.id)}
                  use:tooltip={"Restore"}
                  aria-label="Restore note"
                  class="flex size-7 cursor-pointer items-center justify-center rounded-md text-zinc-400 transition-colors outline-none hover:bg-zinc-800 hover:text-zinc-50 focus-visible:ring-2 focus-visible:ring-[#F5C84B]"
                >
                  <Icon name="rotate-ccw" size={13} />
                </button>
                <button
                  type="button"
                  onclick={() => handlePurge(item.id)}
                  use:tooltip={"Delete forever"}
                  aria-label="Delete forever"
                  class="flex size-7 cursor-pointer items-center justify-center rounded-md text-zinc-400 transition-colors outline-none hover:bg-rose-500/15 hover:text-rose-300 focus-visible:ring-2 focus-visible:ring-[#F5C84B]"
                >
                  <Icon name="trash" size={13} />
                </button>
              {/if}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </Section>

  <Section title="App">
    <Row title="Launch at login" error={errors.launchAtLogin}>
      <Switch label="Launch at login" checked={launchAtLogin} onchange={(v) => flip("launchAtLogin", v)} />
    </Row>
    {#if update?.supported}
      <Row title="Check for updates daily" hint="Never sends your notes" error={errors.checkUpdates}>
        <Switch
          label="Check for updates daily"
          checked={checkUpdates}
          onchange={(v) => flip("checkUpdates", v)}
        />
      </Row>
    {/if}
    {#if update}
      <Row
        title={`Stiq ${update.current}`}
        hint={upToDate ? "Up to date" : null}
        error={update.available ? undefined : errors.update}
      >
        {#if update.supported && !update.available}
          <Button busy={updatePhase === "checking"} done={upToDate} onclick={checkForUpdate}>Check now</Button>
        {/if}
      </Row>
    {/if}
  </Section>

  <Section title="Stiq Pro">
    <Row title="$6 once, for up to 3 PCs" hint="Everything in Stiq, plus:">
      <Button label="See Stiq Pro on the website" onclick={() => void api.openProPage().catch(() => {})}>See Pro</Button>
    </Row>
    <ul class="flex flex-col gap-1.5 px-4 py-3 text-xs text-zinc-300">
      {#each PRO_EXTRAS as extra (extra)}
        <li class="flex items-center gap-2">
          <span class="shrink-0 text-zinc-500" aria-hidden="true"><Icon name="check" size={13} /></span>
          {extra}
        </li>
      {/each}
    </ul>
  </Section>
</main>

<style>
  .preview {
    width: 92px;
    height: 92px;
    margin-right: -4px;
    padding: 5px 4px 4px;
    overflow: hidden;
  }

  .preview :global(.note.mini) {
    transform: scale(0.4);
  }
</style>
