const segmenter = new Intl.Segmenter(undefined, { granularity: 'grapheme' });

/** Counts grapheme clusters (characters as users see them) in the trimmed text. */
export function countGraphemes(text: string): number {
  return Array.from(segmenter.segment(text.trim())).length;
}
