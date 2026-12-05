// Generates messages/en-XA.json (pseudo-locale) from messages/en.json: accented, bracketed text.
// Placeholders such as {seconds} stay intact.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const JSON_INDENT = 2;
const here = dirname(fileURLToPath(import.meta.url));
const source = resolve(here, '../messages/en.json');
const target = resolve(here, '../messages/en-XA.json');

const ACCENTS: Record<string, string> = {
  a: 'á',
  b: 'ƀ',
  c: 'ç',
  d: 'ð',
  e: 'é',
  f: 'ƒ',
  g: 'ĝ',
  h: 'ĥ',
  i: 'í',
  j: 'ĵ',
  k: 'ķ',
  l: 'ļ',
  m: 'ṁ',
  n: 'ñ',
  o: 'ó',
  p: 'þ',
  q: 'ɋ',
  r: 'ŕ',
  s: 'š',
  t: 'ţ',
  u: 'ú',
  v: 'ṽ',
  w: 'ŵ',
  x: 'ẋ',
  y: 'ý',
  z: 'ž',
  A: 'Á',
  B: 'Ɓ',
  C: 'Ç',
  D: 'Ð',
  E: 'É',
  F: 'Ƒ',
  G: 'Ĝ',
  H: 'Ĥ',
  I: 'Í',
  J: 'Ĵ',
  K: 'Ķ',
  L: 'Ļ',
  M: 'Ṁ',
  N: 'Ñ',
  O: 'Ó',
  P: 'Þ',
  Q: 'Ɋ',
  R: 'Ŕ',
  S: 'Š',
  T: 'Ţ',
  U: 'Ú',
  V: 'Ṽ',
  W: 'Ŵ',
  X: 'Ẋ',
  Y: 'Ý',
  Z: 'Ž',
};

function pseudo(text: string): string {
  const parts = text.split(/(\{[^}]*\})/);
  const body = parts
    .map((part) =>
      part.startsWith('{') ? part : [...part].map((ch) => ACCENTS[ch] ?? ch).join(''),
    )
    .join('');
  return `[${body}]`;
}

const messages = JSON.parse(readFileSync(source, 'utf8')) as Record<string, string>;
const out: Record<string, string> = {};
for (const [key, value] of Object.entries(messages)) {
  out[key] = key.startsWith('$') ? value : pseudo(value);
}
writeFileSync(target, `${JSON.stringify(out, null, JSON_INDENT)}\n`);
