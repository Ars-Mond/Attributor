/**
 * Finds where a dragged chip lands in a wrapping chip list.
 *
 * `rects` are the client rects of the other chips in list order. The chips are grouped into rows; the pointer's row is the one whose band, split halfway between rows, contains `y`, and within it the chip whose horizontal middle is right of `x` gives the index. Past the last chip of a row the index follows that chip. An empty list gives 0.
 */
export function calcDropInsert(x: number, y: number, rects: readonly DOMRect[]): number {
    if (!rects.length) return 0;
    const chipH = rects[0].height;

    const rows: {top: number; bottom: number; indices: number[]}[] = [];
    for (let i = 0; i < rects.length; i++) {
        const r = rects[i];
        const row = rows.find(row => Math.abs(row.top - r.top) < chipH * 0.5);
        if (row) {
            row.indices.push(i);
            row.bottom = Math.max(row.bottom, r.bottom);
        } else {
            rows.push({top: r.top, bottom: r.bottom, indices: [i]});
        }
    }
    rows.sort((a, b) => a.top - b.top);

    let targetRow = rows[rows.length - 1];
    for (let r = 0; r < rows.length - 1; r++) {
        const midY = (rows[r].bottom + rows[r + 1].top) / 2;
        if (y <= midY) { targetRow = rows[r]; break; }
    }

    for (const i of targetRow.indices) {
        if (x < rects[i].left + rects[i].width / 2) return i;
    }
    return targetRow.indices[targetRow.indices.length - 1] + 1;
}
