<script lang="ts">
  import { dragNote } from "$lib/api/tauri";
  import type { ColorName } from "$lib/theme/colors";
  import type { ThemeName } from "$lib/theme/registry";
  import type { StickerName } from "$lib/theme/stickers";
  import ColorPicker from "$lib/components/note/ColorPicker.svelte";
  import ThemePicker from "$lib/components/note/ThemePicker.svelte";
  import EmojiPicker from "$lib/components/note/EmojiPicker.svelte";
  import StickerPicker from "$lib/components/note/StickerPicker.svelte";
  import IconButton from "$lib/components/ui/IconButton.svelte";

  let {
    color,
    theme,
    sticker,
    animations = true,
    confirming = false,
    rolledUp = false,
    docked = false,
    barEl = $bindable<HTMLDivElement | undefined>(undefined),
    onpickColor,
    onpickTheme,
    onpickEmoji,
    onpickSticker,
    onchecklist,
    onnew,
    ondelete,
    onminimize,
    onclose,
    onrollup,
    onundock,
    ondragstart,
  }: {
    color: ColorName;
    theme: ThemeName;
    sticker: StickerName;
    animations?: boolean;
    confirming?: boolean;
    rolledUp?: boolean;
    docked?: boolean;
    barEl?: HTMLDivElement;
    onpickColor: (name: ColorName) => void;
    onpickTheme: (name: ThemeName) => void;
    onpickEmoji: (emoji: string) => void;
    onpickSticker: (name: StickerName) => void;
    onchecklist?: () => void;
    onnew: () => void;
    ondelete: () => void;
    onminimize: () => void;
    onclose: () => void;
    onrollup: () => void;
    onundock?: () => void;
    ondragstart?: () => void;
  } = $props();

  function onBarMouseDown(e: MouseEvent) {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest("button")) return;
    if (e.detail === 2) {
      e.preventDefault();
      onrollup();
    } else {
      ondragstart?.();
      void dragNote();
    }
  }
</script>

<div
  bind:this={barEl}
  class="bar"
  role="toolbar"
  aria-label="Note title bar"
  tabindex="-1"
  onmousedown={onBarMouseDown}
>
  <div
    class="relative flex items-center gap-0.5 transition-opacity {rolledUp
      ? 'pointer-events-none opacity-45'
      : ''}"
    inert={rolledUp}
  >
    <ColorPicker value={color} {animations} onpick={onpickColor} />
    <ThemePicker value={theme} {color} {animations} onpick={onpickTheme} />
    <EmojiPicker {animations} onpick={onpickEmoji} />
    <StickerPicker value={sticker} {animations} onpick={onpickSticker} />
    {#if onchecklist}
      <IconButton
        icon="checklist"
        label="Toggle checklist item"
        title="Checklist item (Ctrl+Enter)"
        compact
        onclick={onchecklist}
      />
    {/if}
    {#if docked && onundock}
      <IconButton
        icon="undock"
        label="Undock from screen edge"
        title="Undock from edge"
        compact
        onclick={onundock}
      />
    {/if}
  </div>
  <div class="flex">
    <IconButton icon="plus" label="New note" onclick={onnew} />
    <IconButton icon="trash" label="Delete note" confirm={confirming} onclick={ondelete} />
    <IconButton icon="minus" label="Minimize" onclick={onminimize} />
    <IconButton icon="close" label="Close note" variant="danger" onclick={onclose} />
  </div>
</div>
