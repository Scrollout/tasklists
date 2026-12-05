import { describe, expect, it } from 'vitest';
import { countGraphemes } from '../src/lib/graphemes';
import { aBlankTitle, graphemeEdgeCases, titleOfLength } from './builders';

const ONE = 1;
const [composed, decomposed, thumbsUp, family] = graphemeEdgeCases();

describe('countGraphemes', () => {
  it('counts composed and decomposed "é" as one', () => {
    expect(countGraphemes(composed)).toBe(ONE);
    expect(countGraphemes(decomposed)).toBe(ONE);
  });

  it('counts an emoji as one', () => {
    expect(countGraphemes(thumbsUp)).toBe(ONE);
  });

  it('counts a ZWJ family emoji (many code points) as one', () => {
    expect([...family].length).toBeGreaterThan(ONE);
    expect(countGraphemes(family)).toBe(ONE);
  });

  it('counts the trimmed text', () => {
    const word = titleOfLength(ONE + ONE);
    expect(countGraphemes(`  ${word}  `)).toBe(word.length);
  });

  it('counts blank text as zero', () => {
    expect(countGraphemes(aBlankTitle())).toBe(0);
    expect(countGraphemes('')).toBe(0);
  });

  it('counts plain text by length', () => {
    const length = titleOfLength(ONE + ONE + ONE).length;
    expect(countGraphemes(titleOfLength(length))).toBe(length);
  });
});
