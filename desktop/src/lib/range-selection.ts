export interface RangeSelectionInput<T> {
  readonly orderedIds: readonly T[];
  readonly selectedIds: ReadonlySet<T>;
  readonly anchorId: T | null;
  readonly targetId: T;
  readonly shiftKey: boolean;
}

export interface RangeSelectionResult<T> {
  readonly selectedIds: Set<T>;
  readonly nextAnchorId: T;
}

/**
 * Toggle a single item or select/deselect an inclusive range between the
 * previous anchor item and the clicked target when Shift is held.
 */
export function applyRangeSelection<T>({
  orderedIds,
  selectedIds,
  anchorId,
  targetId,
  shiftKey,
}: RangeSelectionInput<T>): RangeSelectionResult<T> {
  const next = new Set(selectedIds);
  const shouldSelect = !selectedIds.has(targetId);

  if (shiftKey && anchorId !== null) {
    const anchorIndex = orderedIds.indexOf(anchorId);
    const targetIndex = orderedIds.indexOf(targetId);
    if (anchorIndex !== -1 && targetIndex !== -1) {
      const start = Math.min(anchorIndex, targetIndex);
      const end = Math.max(anchorIndex, targetIndex);
      for (let index = start; index <= end; index += 1) {
        const id = orderedIds[index];
        if (shouldSelect) next.add(id);
        else next.delete(id);
      }
      return { selectedIds: next, nextAnchorId: anchorId };
    }
  }

  if (shouldSelect) next.add(targetId);
  else next.delete(targetId);
  return { selectedIds: next, nextAnchorId: targetId };
}
