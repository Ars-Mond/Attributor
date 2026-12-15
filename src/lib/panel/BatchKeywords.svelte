<!--
@component
The keywords field of the batch editor: a strip of file thumbnails, a status line, the parent's input controls, the keyword chips, the Removed row and a summary of unsaved keyword changes.

It works in three modes. Idle shows every keyword with how many files have it; selecting a keyword (keyword mode) lets the strip toggle it per file; selecting a thumbnail (file mode) shows and edits that file's keywords only. The form state is bound from the parent, which saves it with `finalKeywords`.
-->
<script lang="ts">
    import {onDestroy, type Snippet} from "svelte";
    import {t} from "$lib/i18n";
    import {calcDropInsert} from "./calcDropInsert";
    import {
        addKeyword, moveKeyword, removeKeyword, restoreKeyword, setKeywordFile, summarizeChanges,
        type BatchKeywordForm, type BatchStripFile, type BatchTag, type RemovedTag,
    } from "./batchKeywords";

    let {
        files,
        tags = $bindable(),
        removed = $bindable(),
        moved = $bindable(),
        selectedWord = $bindable(null),
        selectedFile = $bindable(null),
        baseTags,
        onPreview,
        controls,
    }: {
        /** The files the form covers, in selection order. */
        files: BatchStripFile[];
        /** Keywords in batch order with the files that have them. */
        tags: BatchTag[];
        /** Keywords removed from every file, shown in the Removed row. */
        removed: RemovedTag[];
        /** Words the user dragged to a new position. */
        moved: Set<string>;
        /** The keyword selected in keyword mode. */
        selectedWord?: string | null;
        /** The file selected in file mode. */
        selectedFile?: string | null;
        /** The tags as they were when the form was built, for the summary line. */
        baseTags: readonly BatchTag[];
        /** Called when a thumbnail is selected, so the viewer can show that file. */
        onPreview?: (path: string) => void;
        /** The input row and keyword actions, rendered between the status line and the chips. */
        controls?: Snippet;
    } = $props();

    const total = $derived(files.length);
    const names = $derived(new Map(files.map(f => [f.path, f.name])));
    const selectedTag = $derived(selectedWord === null ? undefined : tags.find(t => t.word === selectedWord));
    const selectedFileName = $derived(selectedFile === null ? '' : (names.get(selectedFile) ?? selectedFile));

    function apply(next: BatchKeywordForm) {
        tags = next.tags;
        removed = next.removed;
        if (selectedWord !== null && !next.tags.some(t => t.word === selectedWord)) selectedWord = null;
    }

    const form = (): BatchKeywordForm => ({tags, removed});

    // ── Drag and drop ──
    // A press on a chip becomes a drag only after the pointer moves DRAG_THRESHOLD px, so a plain press stays a click. While dragging, the chip stays in place and a caret marks the insert position, so the list never reflows under the pointer.

    const DRAG_THRESHOLD = 5;

    let dragWord = $state<string | null>(null);
    let dropFile = $state<string | null>(null);
    let caret = $state<{left: number; top: number; height: number} | null>(null);
    let listEl = $state<HTMLElement | undefined>(undefined);
    let rootEl = $state<HTMLElement | undefined>(undefined);
    // Set for the click that the browser fires right after a drag ends, so the drop is not also taken as a click.
    let suppressClick = false;
    let endDrag: (() => void) | null = null;

    onDestroy(() => endDrag?.());

    // ── Hover preview (idle mode only) ──

    let hoverWord = $state<string | null>(null);
    let hoverFile = $state<string | null>(null);

    const idle = $derived(selectedWord === null && selectedFile === null && dragWord === null);
    const hoverTag = $derived(idle && hoverWord !== null ? tags.find(t => t.word === hoverWord) : undefined);

    function tileClass(path: string): string {
        if (selectedTag) return selectedTag.files.has(path) ? 'tile--on' : 'tile--off';
        if (selectedFile !== null) return selectedFile === path ? 'tile--sel' : '';
        if (hoverTag) return hoverTag.files.has(path) ? 'tile--on' : 'tile--fade';
        return '';
    }

    function tilePressed(path: string): boolean {
        if (selectedTag) return selectedTag.files.has(path);
        return selectedFile === path;
    }

    function fileList(tag: BatchTag): string {
        return files.filter(f => tag.files.has(f.path)).map(f => f.name).join('\n');
    }

    // ── Mode changes ──

    function clickTile(path: string) {
        if (selectedWord !== null) {
            apply(setKeywordFile(form(), selectedWord, path, !selectedTag?.files.has(path)));
            return;
        }
        if (selectedFile === path) {
            selectedFile = null;
            return;
        }
        selectedFile = path;
        hoverWord = null;
        hoverFile = null;
        onPreview?.(path);
    }

    function clickChip(word: string) {
        if (selectedFile !== null) {
            apply(setKeywordFile(form(), word, selectedFile, true));
            return;
        }
        selectedWord = selectedWord === word ? null : word;
        hoverFile = null;
    }

    function removeChip(word: string) {
        if (selectedFile !== null) apply(setKeywordFile(form(), word, selectedFile, false));
        else apply(removeKeyword(form(), word));
    }

    function addSelectedToAll() {
        if (selectedWord === null) return;
        apply(addKeyword(form(), selectedWord, files.map(f => f.path)));
    }

    function toIdle() {
        selectedWord = null;
        selectedFile = null;
    }

    function handleKeydown(e: KeyboardEvent) {
        if (e.key === 'Escape' && (selectedWord !== null || selectedFile !== null)) {
            e.stopPropagation();
            toIdle();
        }
    }

    // ── Summary ──

    const summary = $derived.by(() => {
        const s = summarizeChanges(baseTags, tags, moved);
        const parts: string[] = [];
        if (s.added) parts.push(t('metadata.batch.kw.summary.added', {n: s.added}));
        if (s.removed) parts.push(t('metadata.batch.kw.summary.removed', {n: s.removed}));
        if (s.changed) parts.push(t('metadata.batch.kw.summary.changed', {n: s.changed}));
        if (s.order) parts.push(t('metadata.batch.kw.summary.order'));
        return parts.length ? t('metadata.batch.kw.summary', {parts: parts.join(', ')}) : '';
    });

    /** Tracks a press on a chip, which becomes a drag past the threshold. A drop on a thumbnail adds the keyword to that file; a drop in the chip list moves the keyword there and marks it as moved. */
    function startPress(e: PointerEvent, word: string) {
        if (e.button !== 0 || endDrag !== null) return;
        if ((e.target as HTMLElement).closest('.chip-remove')) return;

        const chipEl = e.currentTarget as HTMLElement;
        const startX = e.clientX;
        const startY = e.clientY;
        let ghost: HTMLElement | null = null;
        let offsetX = 0;
        let offsetY = 0;
        let insert: number | null = null;

        const begin = () => {
            const rect = chipEl.getBoundingClientRect();
            offsetX = startX - rect.left;
            offsetY = startY - rect.top;
            ghost = chipEl.cloneNode(true) as HTMLElement;
            Object.assign(ghost.style, {
                position: 'fixed',
                left: `${rect.left}px`,
                top: `${rect.top}px`,
                width: `${rect.width}px`,
                margin: '0',
                pointerEvents: 'none',
                zIndex: '9999',
                cursor: 'grabbing',
                boxShadow: '0 4px 16px var(--shadow-heavy)',
                opacity: '0.9',
            });
            document.body.appendChild(ghost);
            dragWord = word;
            hoverWord = null;
            hoverFile = null;
        };

        const track = (x: number, y: number) => {
            const under = document.elementFromPoint(x, y);
            const tile = under?.closest<HTMLElement>('[data-drop-file]');
            if (tile && rootEl?.contains(tile)) {
                dropFile = tile.dataset.dropFile ?? null;
                insert = null;
                caret = null;
                return;
            }
            dropFile = null;
            if (!listEl || !under || !listEl.contains(under)) {
                insert = null;
                caret = null;
                return;
            }
            const rects = [...listEl.querySelectorAll<HTMLElement>('[data-word]')]
                .filter(el => el.dataset.word !== word)
                .map(el => el.getBoundingClientRect());
            insert = calcDropInsert(x, y, rects);
            caret = caretAt(rects, insert, y);
        };

        const onMove = (ev: PointerEvent) => {
            if (!ghost) {
                if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < DRAG_THRESHOLD) return;
                begin();
            }
            ghost!.style.left = `${ev.clientX - offsetX}px`;
            ghost!.style.top = `${ev.clientY - offsetY}px`;
            track(ev.clientX, ev.clientY);
        };

        const finish = (drop: boolean) => {
            document.removeEventListener('pointermove', onMove);
            document.removeEventListener('pointerup', onUp);
            document.removeEventListener('pointercancel', onCancel);
            endDrag = null;
            if (!ghost) return;
            (ghost as HTMLElement).remove();
            suppressClick = true;
            setTimeout(() => { suppressClick = false; }, 0);
            if (drop && dropFile !== null) {
                apply(setKeywordFile(form(), word, dropFile, true));
            } else if (drop && insert !== null) {
                const next = moveKeyword(tags, word, insert);
                if (next.findIndex(t => t.word === word) !== tags.findIndex(t => t.word === word)) {
                    tags = next;
                    moved = new Set([...moved, word]);
                }
            }
            dragWord = null;
            dropFile = null;
            caret = null;
        };

        const onUp = () => finish(true);
        const onCancel = () => finish(false);

        document.addEventListener('pointermove', onMove);
        document.addEventListener('pointerup', onUp);
        document.addEventListener('pointercancel', onCancel);
        endDrag = () => finish(false);
    }

    /** Places the insert caret in the gap before chip `index` or after chip `index - 1`, whichever lies on the pointer's row. */
    function caretAt(rects: DOMRect[], index: number, y: number): {left: number; top: number; height: number} | null {
        if (!listEl || rects.length === 0) return null;
        const base = listEl.getBoundingClientRect();
        const options: {x: number; r: DOMRect}[] = [];
        if (index < rects.length) options.push({x: rects[index].left - 3, r: rects[index]});
        if (index > 0) options.push({x: rects[index - 1].right + 2, r: rects[index - 1]});
        const centre = (r: DOMRect) => Math.abs(r.top + r.height / 2 - y);
        const pick = options.reduce((a, b) => (centre(b.r) < centre(a.r) ? b : a));
        return {left: pick.x - base.left, top: pick.r.top - base.top, height: pick.r.height};
    }
</script>

<!-- Escape returns to idle while focus is inside the field; the group only listens for it. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
    class="field batch-kw"
    role="group"
    aria-label={t('metadata.field.keywords')}
    bind:this={rootEl}
    onkeydown={handleKeydown}
    onclickcapture={(e) => { if (suppressClick) { e.stopPropagation(); e.preventDefault(); } }}
>
    <span class="field-label">{t('metadata.field.keywords')} <span class="hint">— {t('metadata.field.keywords.hint')}</span></span>

    {#if files.length > 0}
        <div class="strip" role="group" aria-label={t('metadata.batch.kw.files')}>
            {#each files as file (file.path)}
                <button
                    class="tile {tileClass(file.path)}"
                    class:tile--over={dropFile === file.path}
                    data-drop-file={file.path}
                    title={file.name}
                    aria-label={file.name}
                    aria-pressed={tilePressed(file.path)}
                    onclick={() => clickTile(file.path)}
                    onpointerenter={() => { hoverFile = file.path; }}
                    onpointerleave={() => { if (hoverFile === file.path) hoverFile = null; }}
                >
                    {#if file.thumb}
                        <img src={file.thumb} alt="" loading="lazy" draggable="false" />
                    {:else}
                        <span class="tile-placeholder"></span>
                    {/if}
                </button>
            {/each}
        </div>
    {/if}

    <div class="status">
        {#if selectedTag}
            <span class="status-text status-text--accent">{t('metadata.batch.kw.wordStatus', {word: selectedTag.word, k: selectedTag.files.size, n: total})}</span>
            {#if selectedTag.files.size < total}
                <button class="status-btn" onclick={addSelectedToAll}>{t('metadata.batch.kw.addToAll')}</button>
            {/if}
            <button class="status-btn" onclick={toIdle}>{t('metadata.batch.kw.done')}</button>
        {:else if selectedFile !== null}
            <span class="status-text status-text--accent" title={selectedFileName}>{t('metadata.batch.kw.fileStatus', {name: selectedFileName})}</span>
            <button class="status-btn" onclick={toIdle}>{t('metadata.batch.kw.allFiles')}</button>
        {:else}
            <span class="status-text">{t('metadata.batch.kw.hint')}</span>
        {/if}
    </div>

    {@render controls?.()}

    {#if tags.length > 0}
        <div
            class="keyword-chips chips"
            class:keyword-chips--dragging={dragWord !== null}
            role="list"
            bind:this={listEl}
        >
            {#each tags as tag (tag.word)}
                {@const k = tag.files.size}
                {@const inFile = selectedFile !== null && tag.files.has(selectedFile)}
                {@const ghost = selectedFile !== null && !inFile}
                {@const partial = selectedFile === null && k < total}
                <span
                    class="chip"
                    class:chip--partial={partial}
                    class:chip--ghost={ghost}
                    class:chip--selected={selectedWord === tag.word}
                    class:chip--dim={idle && hoverFile !== null && !tag.files.has(hoverFile)}
                    class:chip--src={dragWord === tag.word}
                    data-word={tag.word}
                    role="listitem"
                    title={selectedFile === null ? fileList(tag) : undefined}
                    onpointerdown={(e) => startPress(e, tag.word)}
                    onpointerenter={() => { hoverWord = tag.word; }}
                    onpointerleave={() => { if (hoverWord === tag.word) hoverWord = null; }}
                >
                    {#if partial}
                        <span class="chip-fill" style="width:{(k / total) * 100}%"></span>
                    {/if}
                    {#if ghost}
                        <button
                            class="chip-name"
                            onclick={() => clickChip(tag.word)}
                            aria-label={t('metadata.batch.kw.addToFile', {word: tag.word, name: selectedFileName})}
                        >+ {tag.word}</button>
                    {:else if selectedFile !== null}
                        <span class="chip-name">{tag.word}</span>
                    {:else}
                        <button
                            class="chip-name"
                            aria-pressed={selectedWord === tag.word}
                            onclick={() => clickChip(tag.word)}
                        >{tag.word}</button>
                    {/if}
                    {#if partial}
                        <span class="chip-count">{k}/{total}</span>
                    {/if}
                    {#if !ghost}
                        <button
                            class="chip-remove"
                            onclick={() => removeChip(tag.word)}
                            aria-label={selectedFile !== null
                                ? t('metadata.batch.kw.removeFromFile', {word: tag.word, name: selectedFileName})
                                : t('metadata.batch.kw.removeFromAll', {word: tag.word})}
                        >×</button>
                    {/if}
                </span>
            {/each}
            {#if caret}
                <span class="caret" style="left:{caret.left}px;top:{caret.top}px;height:{caret.height}px"></span>
            {/if}
        </div>
    {/if}

    {#if removed.length > 0}
        <div class="removed">
            <span class="removed-label">{t('metadata.batch.kw.removed')}</span>
            {#each removed as entry (entry.word)}
                <span class="chip chip--cut">
                    <span class="chip-name">{entry.word}</span>
                    <button
                        class="chip-restore"
                        onclick={() => apply(restoreKeyword(form(), entry.word))}
                        title={t('metadata.batch.kw.restore', {word: entry.word})}
                        aria-label={t('metadata.batch.kw.restore', {word: entry.word})}
                    >
                        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
                            <path d="M5.5 3 2.5 6l3 3"/>
                            <path d="M2.5 6h7a4 4 0 0 1 0 8H7"/>
                        </svg>
                    </button>
                </span>
            {/each}
        </div>
    {/if}

    {#if summary}
        <p class="summary">{summary}</p>
    {/if}
</div>

<style lang="scss">
    @use 'styles/mixins' as *;

    $tile-size: 44px;
    $tile-gap: 4px;

    // ── Photo strip ──
    .strip {
        @include flex(row, flex-start, flex-start);
        flex-wrap: wrap;
        gap: $tile-gap;
        // Three rows of tiles; more rows scroll inside the strip.
        max-height: $tile-size * 3 + $tile-gap * 2;
        overflow-y: auto;
        @include scrollbar;
    }

    .tile {
        @include btn-reset;
        position: relative;
        flex: none;
        width: $tile-size;
        height: $tile-size;
        border-radius: $radius-sm;
        overflow: hidden;
        background: var(--hover-bg);
        @include transition(opacity, outline-color);

        img {
            display: block;
            width: 100%;
            height: 100%;
            object-fit: cover;
            pointer-events: none;
        }

        // The outline sits inside the tile so the strip's scroll box never clips it.
        &::after {
            content: '';
            position: absolute;
            inset: 0;
            border-radius: inherit;
            pointer-events: none;
        }

        &:focus-visible { outline: none; }
        &:focus-visible::after,
        &--on::after,
        &--sel::after,
        &--over::after {
            box-shadow: inset 0 0 0 2px $accent;
        }

        &--off {
            opacity: 0.35;

            &::after { border: 1px dashed $text-muted; }
        }

        &--fade { opacity: 0.35; }
    }

    .tile-placeholder {
        display: block;
        width: 100%;
        height: 100%;
    }

    // ── Status line ──
    .status {
        @include flex(row, flex-start, center);
        gap: 6px;
        min-height: 24px;
        font-size: $fs-footnote1;
    }

    .status-text {
        flex: 1;
        min-width: 0;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
        color: $text-muted;

        &--accent { color: $accent; }
    }

    .status-btn {
        @include btn-reset;
        flex-shrink: 0;
        padding: 2px 8px;
        border: 1px solid $border;
        border-radius: $radius-sm;
        background: $bg-surface;
        color: $text-secondary;
        font-size: $fs-footnote1;
        white-space: nowrap;
        @include transition(background, color, border-color);

        &:hover {
            background: var(--hover-bg-strong);
            color: $text;
            border-color: $text-muted;
        }
    }

    // ── Chips ──
    .chips { position: relative; }

    .chip {
        position: relative;
        overflow: hidden;
        user-select: none;
        white-space: nowrap;

        // Content stays above the partial fill.
        > :not(.chip-fill) { position: relative; }
    }

    .chip-name {
        @include btn-reset;
        color: inherit;
        font: inherit;
        // Stretch the hit area to the chip's left/top/bottom edges.
        align-self: stretch;
        display: flex;
        align-items: center;
        margin: -3px 0 -3px -8px;
        padding: 0 0 0 8px;
    }

    span.chip-name { cursor: inherit; }

    .chip-fill {
        position: absolute;
        left: 0;
        top: 0;
        bottom: 0;
        background: $chip-bg;
        pointer-events: none;
    }

    .chip-count {
        font-size: $fs-footnote2;
        opacity: 0.75;
    }

    .chip--partial {
        background: transparent;
        border-style: dashed;
    }

    .chip--ghost {
        background: transparent;
        border: 1px dashed $border;
        color: $text-muted;

        .chip-name:hover { color: $text; }
    }

    .chip--selected {
        outline: 2px solid $accent;
        outline-offset: 1px;
    }

    .chip--dim { opacity: 0.35; }
    .chip--src { opacity: 0.4; }

    .chip:has(:focus-visible) {
        outline: 2px solid $accent;
        outline-offset: 1px;
    }

    .chip-name:focus-visible,
    .chip-remove:focus-visible { outline: none; }

    .caret {
        position: absolute;
        width: 2px;
        margin-left: -1px;
        border-radius: 1px;
        background: $accent;
        pointer-events: none;
    }

    // ── Removed row ──
    .removed {
        @include flex(row, flex-start, center);
        flex-wrap: wrap;
        gap: 5px;
        margin-top: 2px;
    }

    .removed-label {
        font-size: $fs-footnote1;
        color: $text-muted;
    }

    .chip--cut {
        background: transparent;
        border-color: $border;
        color: $text-muted;
        cursor: default;

        .chip-name {
            text-decoration: line-through;
            cursor: default;
        }
    }

    .chip-restore {
        @include btn-reset;
        @include flex(row, center, center);
        align-self: stretch;
        margin: -3px -8px -3px 0;
        padding: 0 7px 0 3px;
        color: $text-secondary;
        @include transition(color);

        svg { width: 12px; height: 12px; }

        &:hover { color: $text; }
    }

    // ── Summary ──
    .summary {
        margin: 2px 0 0;
        font-size: $fs-footnote1;
        color: $text-muted;
    }
</style>
