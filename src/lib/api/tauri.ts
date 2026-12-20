import { invoke } from "@tauri-apps/api/core";

export type Note = {
  text: string;
  color: string;
  theme: string;
  sticker?: string;
  dock_side?: "left" | "right" | null;
  undocked_bounds?: [number, number, number, number] | null;
};

export type Settings = {
  default_color: string;
  default_theme: string;
  font_size: number;
  always_on_top: boolean;
  animations: boolean;
  launch_at_login: boolean;
  new_note_shortcut: string;
  /** Shows or hides all notes. Empty when off. */
  toggle_notes_shortcut: string;
  check_updates: boolean;
  sounds: boolean;
};

export type TrashItem = {
  id: string;
  deleted_at_ms: number;
  text: string;
  color: string;
};

export function getSettings(): Promise<Settings> {
  return invoke("get_settings");
}

export function setSettings(settings: Settings): Promise<void> {
  return invoke("set_settings", { settings });
}

export const loadNote = (id: string) => invoke<Note>("load_note", { id });
export const saveNote = (id: string, note: Note) => invoke<void>("save_note", { id, note });
export const newNote = () => invoke<void>("new_note");
export const reopenNote = (id: string) => invoke<void>("reopen_note", { id });
export type TabTip = { owner: string; side: "left" | "right"; text: string };
export const showTabTip = (side: "left" | "right", text: string, width: number) =>
  invoke<void>("show_tab_tip", { side, text, width });
export const hideTabTip = () => invoke<void>("hide_tab_tip");
export const tabTipFaded = (expired: boolean) => invoke<void>("tab_tip_faded", { expired });
export const currentTabTip = () => invoke<TabTip | null>("current_tab_tip");
export const revealNote = () => invoke<void>("reveal_note");
export const setRollupState = (id: string, expanded: [number, number] | null) =>
  invoke<void>("set_rollup_state", { id, expanded });
export const setDockState = (id: string, bounds: [number, number, number, number] | null) =>
  invoke<void>("set_dock_state", { id, bounds });
export const claimTabSlot = (
  id: string,
  slot: { edge: number; y: number; height: number; gap: number; top: number; bottom: number },
) => invoke<number>("claim_tab_slot", { id, ...slot });
export type UpdateStatus = {
  supported: boolean;
  current: string;
  available: string | null;
  notes: string | null;
};
export const updateStatus = () => invoke<UpdateStatus>("update_status");
export const checkForUpdate = () => invoke<UpdateStatus>("check_for_update");
export const installUpdate = () => invoke<void>("install_update");
export const noteFlushed = () => invoke<void>("note_flushed");
export const deleteNote = (id: string) => invoke<void>("delete_note", { id });
export const listTrash = () => invoke<TrashItem[]>("list_trash");
export const restoreTrashNote = (id: string) => invoke<void>("restore_trash_note", { id });
export const purgeTrashNote = (id: string) => invoke<void>("purge_trash_note", { id });
export const emptyTrash = () => invoke<void>("empty_trash");
/** Use these instead of the window's own drag calls, which can leave a note stuck. */
export const dragNote = () => invoke<void>("drag_note");
export const prepareResize = () => invoke<void>("prepare_resize");
export const isLeftMouseDown = () => invoke<boolean>("is_left_mouse_down");

/** Opens the Stiq Pro section of the website in the browser. */
export const openProPage = () => invoke<void>("open_pro_page");
