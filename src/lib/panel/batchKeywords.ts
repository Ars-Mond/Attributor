/**
 * Keyword model of the batch editor: the batch-wide keyword order with the files that hold each keyword, the keywords the user removed, and the rule that turns this form into the keyword list written to each file.
 *
 * Every function is pure and returns new arrays and sets instead of changing its arguments, so the module runs under plain Node and the callers can keep the form in non-deep reactive state.
 */

/** A keyword of the batch form: the word and the paths of the files that have it. */
export interface BatchTag {
    word: string;
    files: Set<string>;
}

/** A keyword the user removed from every file, kept so it can be restored at `index` with its former `files`. */
export interface RemovedTag {
    word: string;
    files: Set<string>;
    index: number;
}

/** The editable keyword part of the batch form: `tags` in batch order and the Removed row. A word is never in both. */
export interface BatchKeywordForm {
    tags: BatchTag[];
    removed: RemovedTag[];
}

/** A file of the batch as the thumbnail strip shows it. `thumb` is an image URL, or `null` while its cached thumbnail is not ready (a placeholder is shown). */
export interface BatchStripFile {
    path: string;
    name: string;
    thumb: string | null;
}

/** Counts of unsaved keyword changes, as shown in the summary line. */
export interface BatchChangeSummary {
    /** Keywords that no file had when the form was built. */
    added: number;
    /** Keywords some file had when the form was built and no file has now. */
    removed: number;
    /** Keywords present before and now whose set of files differs. */
    changed: number;
    /** Whether a keyword that is still in the form was dragged to a new position. */
    order: boolean;
}

/**
 * Builds the batch tags from each file's keywords.
 *
 * The result is the union of the keywords of `paths` in first-appearance order, going file by file, each with the set of paths that have it. Words are compared exactly and keep their case; paths missing from `keywordsByPath` contribute nothing.
 */
export function buildBatchTags(paths: readonly string[], keywordsByPath: ReadonlyMap<string, readonly string[]>): BatchTag[] {
    const tags: BatchTag[] = [];
    const byWord = new Map<string, BatchTag>();
    for (const path of paths) {
        const words = keywordsByPath.get(path);
        if (!words) continue;
        for (const word of words) {
            let tag = byWord.get(word);
            if (!tag) {
                tag = {word, files: new Set()};
                byWord.set(word, tag);
                tags.push(tag);
            }
            tag.files.add(path);
        }
    }
    return tags;
}

/**
 * Computes the keywords written to the file at `path` when the batch is saved.
 *
 * `current` is the file's latest keyword list (`undefined` when its metadata did not load) and `base` its list when the form was built. `total` is the number of files the form covers.
 *
 * - Without `current`, the result is the words of the tags every file has, in batch order.
 * - Otherwise a word the user edited for this file (its presence in the form differs from `base`) follows the form; every other word follows `current`, so changes made to the file after the form was built survive.
 * - Words the user dragged (`moved`) or that are new to the file take the positions the batch order gives them; the other words keep their relative order from `current`. A file whose kept words equal `current` and contain nothing to place gets `current` back unchanged, duplicates included.
 */
export function finalKeywords(
    path: string,
    current: readonly string[] | undefined,
    base: readonly string[] | undefined,
    tags: readonly BatchTag[],
    moved: ReadonlySet<string>,
    total: number,
): string[] {
    if (current === undefined) {
        return tags.filter(t => t.files.size === total).map(t => t.word);
    }

    const baseSet = new Set(base ?? current);
    const currentSet = new Set(current);
    const tagWords = new Set(tags.map(t => t.word));
    const keeps = (word: string, inForm: boolean): boolean => {
        const edited = inForm !== baseSet.has(word);
        return edited ? inForm : currentSet.has(word);
    };

    // T: kept tag words in batch order, then kept words unknown to the form in `current` order.
    const sequence: string[] = [];
    for (const tag of tags) {
        if (keeps(tag.word, tag.files.has(path))) sequence.push(tag.word);
    }
    const currentUnique = [...currentSet];
    for (const word of currentUnique) {
        if (!tagWords.has(word) && keeps(word, false)) sequence.push(word);
    }

    const keptSet = new Set(sequence);
    const isPlaced = (word: string) => moved.has(word) || !currentSet.has(word);
    const anyPlaced = sequence.some(isPlaced);
    if (!anyPlaced && keptSet.size === currentSet.size) {
        // Kept words are a subset of `current` (nothing is placed), so equal sizes mean equal sets.
        return [...current];
    }

    const rest = currentUnique.filter(w => keptSet.has(w) && !isPlaced(w));
    let next = 0;
    return sequence.map(word => (isPlaced(word) ? word : rest[next++]));
}

/**
 * Computes the keywords written to a file the form does not cover, that is, one whose metadata had not loaded when the form was built.
 *
 * The form holds no per-file edits for such a file. It keeps its `current` keywords except the ones in the Removed row, followed by the keywords every covered file has and it lacks, in batch order. Without `current` it gets only those common keywords.
 */
export function uncoveredKeywords(
    current: readonly string[] | undefined,
    tags: readonly BatchTag[],
    removed: readonly RemovedTag[],
    total: number,
): string[] {
    const common = tags.filter(t => t.files.size === total).map(t => t.word);
    if (current === undefined) return common;
    const gone = new Set(removed.map(r => r.word));
    const kept = current.filter(w => !gone.has(w));
    const keptSet = new Set(kept);
    return [...kept, ...common.filter(w => !keptSet.has(w))];
}

/**
 * Adds `word` to the given files.
 *
 * A word in the Removed row leaves it and is added like a new word. An existing tag gains the files; a new word is appended to the end of the batch order.
 */
export function addKeyword(form: BatchKeywordForm, word: string, files: Iterable<string>): BatchKeywordForm {
    const removed = form.removed.filter(r => r.word !== word);
    const index = form.tags.findIndex(t => t.word === word);
    if (index < 0) {
        return {tags: [...form.tags, {word, files: new Set(files)}], removed};
    }
    const tag = form.tags[index];
    const merged = new Set(tag.files);
    for (const f of files) merged.add(f);
    const tags = [...form.tags];
    tags[index] = {word, files: merged};
    return {tags, removed};
}

/** Removes `word` from every file and moves it to the Removed row with its position and files. Unknown words leave the form as it is. */
export function removeKeyword(form: BatchKeywordForm, word: string): BatchKeywordForm {
    const index = form.tags.findIndex(t => t.word === word);
    if (index < 0) return form;
    const tag = form.tags[index];
    return {
        tags: form.tags.filter((_, i) => i !== index),
        removed: [...form.removed, {word, files: tag.files, index}],
    };
}

/** Moves every keyword to the Removed row, each with its current position. */
export function removeAllKeywords(form: BatchKeywordForm): BatchKeywordForm {
    return {
        tags: [],
        removed: [...form.removed, ...form.tags.map((t, index) => ({word: t.word, files: t.files, index}))],
    };
}

/** Puts a removed keyword back at its former position (or the end, when the list is shorter now) with its former files. */
export function restoreKeyword(form: BatchKeywordForm, word: string): BatchKeywordForm {
    const entry = form.removed.find(r => r.word === word);
    if (!entry) return form;
    const removed = form.removed.filter(r => r !== entry);
    if (form.tags.some(t => t.word === word)) return {tags: form.tags, removed};
    const tags = [...form.tags];
    tags.splice(Math.min(entry.index, tags.length), 0, {word, files: new Set(entry.files)});
    return {tags, removed};
}

/**
 * Adds `word` to the file at `path` or takes it off.
 *
 * Taking it off the last file that has it moves the keyword to the Removed row, with the file it was last in.
 */
export function setKeywordFile(form: BatchKeywordForm, word: string, path: string, on: boolean): BatchKeywordForm {
    const index = form.tags.findIndex(t => t.word === word);
    if (index < 0) return on ? addKeyword(form, word, [path]) : form;
    const tag = form.tags[index];
    if (tag.files.has(path) === on) return form;
    if (!on && tag.files.size === 1) return removeKeyword(form, word);
    const files = new Set(tag.files);
    if (on) files.add(path);
    else files.delete(path);
    const tags = [...form.tags];
    tags[index] = {word, files};
    return {tags, removed: form.removed};
}

/** Moves `word` so it lands at `insert`, an index into the tag list without that word. */
export function moveKeyword(tags: readonly BatchTag[], word: string, insert: number): BatchTag[] {
    const index = tags.findIndex(t => t.word === word);
    if (index < 0) return [...tags];
    const rest = tags.filter((_, i) => i !== index);
    rest.splice(Math.max(0, Math.min(insert, rest.length)), 0, tags[index]);
    return rest;
}

/** Counts the keyword changes between the form as built (`baseTags`) and as it is now. */
export function summarizeChanges(baseTags: readonly BatchTag[], tags: readonly BatchTag[], moved: ReadonlySet<string>): BatchChangeSummary {
    const before = new Map(baseTags.map(t => [t.word, t.files]));
    const now = new Map(tags.map(t => [t.word, t.files]));
    let added = 0;
    let changed = 0;
    for (const [word, files] of now) {
        const old = before.get(word);
        if (!old) added++;
        else if (old.size !== files.size || [...old].some(f => !files.has(f))) changed++;
    }
    let removed = 0;
    for (const word of before.keys()) {
        if (!now.has(word)) removed++;
    }
    const order = [...moved].some(w => now.has(w));
    return {added, removed, changed, order};
}

/** A comparable snapshot of the tags: each word in batch order with its sorted file list. */
export function tagsSignature(tags: readonly BatchTag[]): [string, string[]][] {
    return tags.map(t => [t.word, [...t.files].sort()]);
}
