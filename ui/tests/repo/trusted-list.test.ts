import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const repo = new URL('../../../', import.meta.url).pathname;
const listPath = join(repo, 'proofs/trusted-list.md');
/** Rule catalogs (PR-<n>) of the features whose proofs the list covers. */
const modelPaths = [
  join(repo, 'specs/002-proved-domain/data-model.md'),
  join(repo, 'specs/005-verus-pilot/data-model.md'),
];
const reasons = [
  'database behavior',
  'i/o and sql',
  'http layer',
  'ui',
  'assumed library fact',
  'trusted code',
  'tool trust',
];
const requiredFrs = ['001 FR-010', '001 FR-018', '001 FR-023', '005 FR-001', '005 FR-002'];
const requirementHeader = 'Requirement';
const requirementColumn = 2;
const entryColumns = 5;
const completenessColumns = 3;
const headerRows = 2;
const reasonColumn = 3;
const testsColumn = 4;
const coveredByColumn = 2;

type Row = string[];

/** Rows of the first table whose header row starts with `firstHeader`. */
function tableRows(text: string, firstHeader: string): Row[] {
  const lines = text.split('\n');
  const start = lines.findIndex((line) =>
    new RegExp(`^\\| ${escapeRegExp(firstHeader)}\\s*\\|`).test(line),
  );
  if (start < 0) return [];
  // Skip the header and the separator row.
  return tableAt(lines, start, headerRows);
}

/** The header cells of the first table whose header row starts with `firstHeader`. */
function tableHeader(text: string, firstHeader: string): Row {
  const lines = text.split('\n');
  const start = lines.findIndex((line) =>
    new RegExp(`^\\| ${escapeRegExp(firstHeader)}\\s*\\|`).test(line),
  );
  return start < 0 ? [] : (tableAt(lines, start, 0)[0] ?? []);
}

/** The cells of each table row from line `start + skip` to the first line that is not a row. */
function tableAt(lines: string[], start: number, skip: number): Row[] {
  const rows: Row[] = [];
  for (const line of lines.slice(start + skip)) {
    if (!line.startsWith('|')) break;
    rows.push(
      line
        .slice(1, line.lastIndexOf('|'))
        .split('|')
        .map((cell) => cell.trim()),
    );
  }
  return rows;
}

function read(path: string): string {
  return existsSync(path) ? readFileSync(path, 'utf8') : '';
}

function files(dir: string, extension: string): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      return entry.name === 'node_modules' || entry.name === 'target' ? [] : files(path, extension);
    }
    return path.endsWith(extension) ? [path] : [];
  });
}

function sources(): { rust: string; ui: string } {
  const crates = join(repo, 'crates');
  const rustFiles = readdirSync(crates).flatMap((name) => {
    const crate = join(crates, name);
    if (!statSync(crate).isDirectory()) return [];
    return [...files(join(crate, 'tests'), '.rs'), ...files(join(crate, 'src'), '.rs')];
  });
  const uiFiles = [
    ...files(join(repo, 'ui/e2e'), '.ts'),
    ...files(join(repo, 'ui/tests'), '.test.ts'),
  ];
  return {
    rust: rustFiles.map((file) => readFileSync(file, 'utf8')).join('\n'),
    ui: uiFiles.map((file) => readFileSync(file, 'utf8')).join('\n'),
  };
}

function backticked(cell: string): string[] {
  return [...cell.matchAll(/`([^`]+)`/g)].map((match) => match[1]);
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

const list = read(listPath);
const entries = tableRows(list, 'ID').filter((row) => row[0].startsWith('TL-'));
const completeness = tableRows(list, requirementHeader);

describe('trusted list', () => {
  it('us3_01_each_entry_states_assumption_reason_and_tests', () => {
    expect(entries.length, 'proofs/trusted-list.md has no entries').toBeGreaterThan(0);
    // Entries trace to more than one spec, so each value names its feature (e.g. `005 FR-002`).
    expect(tableHeader(list, 'ID')[requirementColumn], 'entries table column 3').toBe(
      requirementHeader,
    );
    for (const row of entries) {
      expect(row, `${row[0]} column count`).toHaveLength(entryColumns);
      expect(row[0], 'ID form').toMatch(/^TL-\d+$/);
      for (const [index, cell] of row.entries()) {
        expect(cell, `${row[0]} column ${String(index + 1)} is empty`).not.toBe('');
      }
      expect(reasons, `${row[0]} reason`).toContain(row[reasonColumn].toLowerCase());
      expect(backticked(row[testsColumn]).length, `${row[0]} names no test`).toBeGreaterThan(0);
    }
    const ids = entries.map((row) => row[0]);
    expect(new Set(ids).size, 'IDs are unique').toBe(ids.length);
  });

  it('us3_02_every_named_test_exists', () => {
    const { rust, ui } = sources();
    expect(entries.length, 'proofs/trusted-list.md has no entries').toBeGreaterThan(0);
    const failures: string[] = [];
    for (const row of entries) {
      for (const name of backticked(row[testsColumn])) {
        const pattern = escapeRegExp(name);
        const isPath = name.includes('/');
        const found = isPath
          ? existsSync(join(repo, name))
          : new RegExp(`fn ${pattern}\\b`).test(rust) ||
            new RegExp(`test\\(\\s*['"]${pattern}['"]`).test(ui);
        if (!found) failures.push(`${row[0]} names missing test ${name}`);
      }
    }
    expect(failures).toEqual([]);
  });

  it('us3_03_every_rule_part_is_proved_or_listed', () => {
    const rules = new Set(
      modelPaths.flatMap((path) =>
        tableRows(read(path), 'ID')
          .map((row) => row[0])
          .filter((id) => id.startsWith('PR-')),
      ),
    );
    const listed = new Set(entries.map((row) => row[0]));
    const failures: string[] = [];
    for (const fr of requiredFrs) {
      const rows = completeness.filter((row) => row[0] === fr);
      if (rows.length === 0) failures.push(`${fr} has no row`);
      for (const row of rows) {
        if (row.length !== completenessColumns) failures.push(`${fr} row has wrong columns`);
        const ids = row[coveredByColumn]?.match(/(?:PR|TL)-\d+/g) ?? [];
        if (ids.length === 0) failures.push(`${fr} part "${row[1]}" names no PR or TL`);
        for (const id of ids) {
          const known = id.startsWith('PR-') ? rules.has(id) : listed.has(id);
          if (!known) failures.push(`${fr} part "${row[1]}" names unknown ${id}`);
        }
      }
    }
    expect(failures).toEqual([]);
  });
});
