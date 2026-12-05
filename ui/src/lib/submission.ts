const UUID_BYTES = 16;
const VERSION_BYTE = 6;
const VARIANT_BYTE = 8;
const LOW_NIBBLE_MASK = 0x0f;
const LOW_SIX_BITS_MASK = 0x3f;
const VERSION_4_BITS = 0x40;
const VARIANT_BITS = 0x80;
const HEX_RADIX = 16;
const HEX_DIGITS_PER_BYTE = 2;
/** Returns a v4 UUID; works in non-secure contexts where `crypto.randomUUID` is missing. */
export function generateUuid(): string {
  if (typeof crypto.randomUUID === 'function') return crypto.randomUUID();
  const bytes = new Uint8Array(UUID_BYTES);
  crypto.getRandomValues(bytes);
  bytes[VERSION_BYTE] = (bytes[VERSION_BYTE] & LOW_NIBBLE_MASK) | VERSION_4_BITS;
  bytes[VARIANT_BYTE] = (bytes[VARIANT_BYTE] & LOW_SIX_BITS_MASK) | VARIANT_BITS;
  const hex = Array.from(bytes, (b) => b.toString(HEX_RADIX).padStart(HEX_DIGITS_PER_BYTE, '0'));
  // 8-4-4-4-12 hex digits
  return hex.join('').replace(/^(.{8})(.{4})(.{4})(.{4})(.{12})$/, '$1-$2-$3-$4-$5');
}

/**
 * Tracks the `Idempotency-Key` of one form (research R3):
 * new text → new key; same text after a failure or lost response → same key;
 * after success → new key.
 */
export class Submission {
  #text: string | null = null;
  #key: string | null = null;
  readonly #newKey: () => string;

  constructor(newKey: () => string = generateUuid) {
    this.#newKey = newKey;
  }

  keyFor(text: string): string {
    if (this.#key === null || this.#text !== text) {
      this.#key = this.#newKey();
      this.#text = text;
    }
    return this.#key;
  }

  succeeded(): void {
    this.#key = null;
    this.#text = null;
  }
}
