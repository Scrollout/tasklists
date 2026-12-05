const segmenter = new Intl.Segmenter(undefined, { granularity: 'grapheme' });

/** Counts grapheme clusters (characters as users see them) in the trimmed text. */
export function countGraphemes(text: string): number {
  let count = 0;
  for (const _ of segmenter.segment(text.trim())) {
    void _;
    count += 1;
  }
  return count;
}
