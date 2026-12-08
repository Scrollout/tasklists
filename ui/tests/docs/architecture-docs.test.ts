import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { basename, dirname, join, relative, resolve, sep } from 'node:path';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

// Checks of the arc42 architecture bundle (spec 006, research R6) that the OKF validator does not
// do. Each test is named after its acceptance scenario (constitution III).

const repo = resolve(new URL('../../../', import.meta.url).pathname);
const bundleRoot = join(repo, 'docs/architecture');
const constitutionPath = '.specify/memory/constitution.md';
const dataModelPath = 'specs/006-arc42-okf-docs/data-model.md';
const agentsPath = 'AGENTS.md';
const justfilePath = 'justfile';

/** Section file names, arc42 order (contracts/bundle-layout.md). */
const sectionFiles = [
  '01-introduction-and-goals.md',
  '02-architecture-constraints.md',
  '03-context-and-scope.md',
  '04-solution-strategy.md',
  '05-building-block-view.md',
  '06-runtime-view.md',
  '07-deployment-view.md',
  '08-cross-cutting-concepts.md',
  '09-architecture-decisions.md',
  '10-quality-requirements.md',
  '11-risks-and-technical-debts.md',
  '12-glossary.md',
];
const sectionsDir = 'sections';
// Section files and titles start with the two-digit arc42 number, e.g. `01`.
const sectionNumber = /^\d{2}/;
const reservedNames = new Set(['index.md', 'log.md']);
const arc42TemplateUrl = 'https://github.com/arc42/arc42-template';
// The arc42 credit: an extension key of the root frontmatter (OKF §4.1, §8.1; FR-008).
const creditKey = 'x-tasklists-structure';
const arc42License = 'CC-BY-SA-4.0';
// Index headings name the concept type, as in the OKF sample bundles (e.g. `# Metric`).
const sectionsHeading = '# arc42 Section';
const noSourcePhrase = 'No source in the repository describes';
const fillerLinePrefix = '- Do not hedge or add filler';
const sectionSourcesHeader = 'Section';
const budgetTableHeader = 'Metric';
const budgetPrinciple = '### VII.';
/** A one-character pin value cannot be told apart from a list number or a scenario number. */
const shortestCheckedValue = 2;
const headerRows = 2;
const sectionNumberLength = 2;
const sourcesColumn = 1;
const budgetColumn = 1;

type Frontmatter = Record<string, unknown>;

interface Doc {
  /** Absolute path. */
  path: string;
  /** Path from the bundle root, with `/`. */
  rel: string;
  frontmatter: Frontmatter | null;
  body: string;
}

type TargetKind = 'url' | 'concept' | 'bundle-file' | 'repository';

interface Target {
  kind: TargetKind;
  /** Absolute path; empty for a URL. */
  path: string;
}

function read(path: string): string {
  return readFileSync(path, 'utf8');
}

function markdownFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true })
    .flatMap((entry) => {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) return markdownFiles(path);
      return entry.name.endsWith('.md') ? [path] : [];
    })
    .sort();
}

function isRecord(value: unknown): value is Frontmatter {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** Frontmatter (OKF §4: first line `---`, up to the next `---` line) and body. */
function splitFrontmatter(text: string): { frontmatter: Frontmatter | null; body: string } {
  const lines = text.split('\n');
  if (lines[0]?.trim() !== '---') return { frontmatter: null, body: text };
  const end = lines.findIndex((line, index) => index > 0 && line.trim() === '---');
  if (end < 0) return { frontmatter: null, body: text };
  const data: unknown = parse(lines.slice(1, end).join('\n'));
  return { frontmatter: isRecord(data) ? data : null, body: lines.slice(end + 1).join('\n') };
}

/** Each `.md` file of a bundle. Throws if the root is missing or holds no concept. */
function readBundle(root: string): Doc[] {
  if (!existsSync(root)) throw new Error(`bundle root ${relative(repo, root)} does not exist`);
  const docs = markdownFiles(root).map((path) => ({
    path,
    rel: relative(root, path).split(sep).join('/'),
    ...splitFrontmatter(read(path)),
  }));
  if (!docs.some(isConcept)) throw new Error(`bundle ${relative(repo, root)} holds no concept`);
  return docs;
}

function isConcept(doc: Doc): boolean {
  return !reservedNames.has(basename(doc.path));
}

/** Body text without fenced code blocks and inline code (the rule of `validate.py`). */
function stripCode(body: string): string {
  const kept: string[] = [];
  let fence: string | null = null;
  for (const line of body.split('\n')) {
    const marker = /^\s*(`{3,}|~{3,})/.exec(line)?.[1];
    if (fence !== null) {
      if (marker !== undefined && marker.startsWith(fence)) fence = null;
      continue;
    }
    if (marker !== undefined) {
      fence = marker;
      continue;
    }
    kept.push(line.replace(/`[^`]*`/g, ''));
  }
  return kept.join('\n');
}

/** Link targets: `[text](target)`, not images (`validate.py` `LINK_RE`). */
function bodyLinks(body: string): string[] {
  const linkPattern = /(?<!!)\[[^\]]*\]\(\s*<?([^)\s>]+)>?(?:\s+"[^"]*")?\s*\)/g;
  return [...stripCode(body).matchAll(linkPattern)].flatMap((match) =>
    match[1] === undefined ? [] : [match[1]],
  );
}

/** Footnote labels used in the body (`[^label]`). */
function footnoteLabels(body: string): string[] {
  return [...stripCode(body).matchAll(/\[\^([^\]\s]+)\]/g)].flatMap((match) =>
    match[1] === undefined ? [] : [match[1]],
  );
}

/** Resolve a link or path field by OKF §6: a URL; `/` from the bundle root; else from the file. */
function resolveTarget(target: string, docPath: string, root: string): Target {
  if (/^[a-z][a-z0-9+.-]*:/i.test(target)) return { kind: 'url', path: '' };
  const clean = decodeURIComponent(target.split('#')[0]?.split('?')[0] ?? '');
  const path = clean.startsWith('/') ? join(root, clean) : resolve(dirname(docPath), clean);
  const fromRoot = relative(root, path);
  if (fromRoot.startsWith('..')) return { kind: 'repository', path };
  const isConceptFile = path.endsWith('.md') && !reservedNames.has(basename(path));
  return { kind: isConceptFile ? 'concept' : 'bundle-file', path };
}

function sources(doc: Doc): Frontmatter[] {
  const value = doc.frontmatter?.sources;
  return Array.isArray(value) ? value.filter(isRecord) : [];
}

function stringField(record: Frontmatter | null | undefined, key: string): string {
  const value = record?.[key];
  return typeof value === 'string' ? value : '';
}

/** The cells of each row of the first table whose header row starts with `firstHeader`. */
function tableRows(text: string, firstHeader: string): string[][] {
  const lines = text.split('\n');
  const start = lines.findIndex((line) => line.startsWith(`| ${firstHeader} `));
  if (start < 0) return [];
  const rows: string[][] = [];
  for (const line of lines.slice(start + headerRows)) {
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

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** A path of the "Section sources" table as a pattern: `*` is one path part, `00N` a feature. */
function pathPattern(token: string): RegExp {
  const pattern = escapeRegExp(token).replace(/\\\*/g, '[^/]*').replace(/00N/g, '00\\d');
  return new RegExp(token.endsWith('/') ? `^${pattern}` : `^${pattern}$`);
}

/** Repository paths of the "Section sources" table, by section number (e.g. "01"). */
function plannedSources(): Map<string, RegExp[]> {
  const planned = new Map<string, RegExp[]>();
  for (const row of tableRows(read(join(repo, dataModelPath)), sectionSourcesHeader)) {
    const number = row[0]?.slice(0, sectionNumberLength) ?? '';
    const cell = row[sourcesColumn] ?? '';
    const tokens = [...cell.matchAll(/`([^`]+)`/g)].flatMap((match) =>
      match[1] === undefined ? [] : [match[1]],
    );
    const paths = tokens.filter(
      (token) => token.includes('/') || token.includes('*') || existsSync(join(repo, token)),
    );
    if (/constitution/i.test(cell)) paths.push(constitutionPath);
    planned.set(number, paths.map(pathPattern));
  }
  return planned;
}

/** Values the justfile pins (`name := "value"` with a digit). */
function justfileValues(): string[] {
  return [...read(join(repo, justfilePath)).matchAll(/^\w+ := "([^"]*\d[^"]*)"$/gm)].flatMap(
    (match) =>
      match[1] !== undefined && match[1].length >= shortestCheckedValue ? [match[1]] : [],
  );
}

/** Budget cells of the constitution Principle VII table, split at ", " (e.g. `p95 ≤ 25 ms`). */
function budgetValues(): string[] {
  const text = read(join(repo, constitutionPath));
  const start = text.indexOf(budgetPrinciple);
  const end = text.indexOf('\n### ', start + 1);
  return tableRows(text.slice(start, end), budgetTableHeader).flatMap((row) =>
    (row[budgetColumn] ?? '').split(', ').filter((value) => value !== ''),
  );
}

/** A value as a whole token: not inside a longer number, word, version, or path. */
function containsValue(text: string, value: string): boolean {
  return new RegExp(`(?<![\\w.:/-])${escapeRegExp(value)}(?![\\w.])`).test(text);
}

/** The words that the `AGENTS.md` Voice line forbids, as written there in quotes. */
function fillerWords(): string[] {
  const line = read(join(repo, agentsPath))
    .split('\n')
    .find((text) => text.startsWith(fillerLinePrefix));
  return [...(line ?? '').matchAll(/"([^"]+)"/g)].flatMap((match) =>
    match[1] === undefined ? [] : [match[1]],
  );
}

function rootIndex(docs: Doc[]): Doc {
  const root = docs.find((doc) => doc.rel === 'index.md');
  if (root === undefined) throw new Error('docs/architecture/index.md does not exist');
  return root;
}

describe('User Story 1: read the architecture in arc42 order', () => {
  it('us1_01_root_leads_to_12_sections_in_arc42_order', () => {
    const docs = readBundle(bundleRoot);
    const root = rootIndex(docs);
    // The root lists only subdirectories, as the OKF sample bundles do.
    const rootTargets = bodyLinks(root.body).map((target) =>
      relative(bundleRoot, resolveTarget(target, root.path, bundleRoot).path),
    );
    expect(rootTargets).toContain(`${sectionsDir}/index.md`);
    for (const target of rootTargets) expect(basename(target), target).toBe('index.md');
    const index = docs.find((doc) => doc.rel === `${sectionsDir}/index.md`);
    if (index === undefined) throw new Error(`${sectionsDir}/index.md does not exist`);
    expect(index.body.trimStart().startsWith(sectionsHeading)).toBe(true);
    const linked = bodyLinks(index.body).map((target) => basename(target));
    expect(linked).toEqual(sectionFiles);
    for (const file of sectionFiles) {
      const concept = docs.find((doc) => doc.rel === `${sectionsDir}/${file}`);
      if (concept === undefined) throw new Error(`${file} does not exist`);
      // Entry form of the OKF reference generator (src/reference_agent/bundle/index.py):
      // `* [<title>](<file>) - <description>`, sorted by title; the NN title prefix keeps arc42 order.
      const title = stringField(concept.frontmatter, 'title');
      const description = stringField(concept.frontmatter, 'description');
      expect(title.match(sectionNumber)?.[0], `title of ${file}`).toBe(
        file.match(sectionNumber)?.[0],
      );
      expect(index.body.split('\n'), `entry for ${file}`).toContain(
        `* [${title}](${file}) - ${description}`,
      );
    }
  });

  it('us1_02_each_statement_names_an_existing_source', () => {
    const docs = readBundle(bundleRoot);
    for (const doc of docs.filter(isConcept)) {
      const fm = doc.frontmatter;
      for (const key of ['type', 'title', 'description']) {
        expect(stringField(fm, key), `${doc.rel}: ${key}`).not.toBe('');
      }
      const generated = fm?.generated;
      expect(
        isRecord(generated) ? stringField(generated, 'by') : '',
        `${doc.rel}: generated.by`,
      ).not.toBe('');
      expect(
        isRecord(generated) ? stringField(generated, 'at') : '',
        `${doc.rel}: generated.at`,
      ).not.toBe('');
      const list = sources(doc);
      expect(list.length, `${doc.rel}: sources`).toBeGreaterThan(0);
      for (const source of list) {
        for (const key of ['id', 'resource', 'title']) {
          expect(stringField(source, key), `${doc.rel}: sources[].${key}`).not.toBe('');
        }
        const target = resolveTarget(stringField(source, 'resource'), doc.path, bundleRoot);
        if (target.kind !== 'url') {
          expect(
            existsSync(target.path),
            `${doc.rel}: source ${stringField(source, 'resource')}`,
          ).toBe(true);
        }
      }
      for (const link of bodyLinks(doc.body)) {
        const target = resolveTarget(link, doc.path, bundleRoot);
        if (target.kind !== 'url')
          expect(existsSync(target.path), `${doc.rel}: link ${link}`).toBe(true);
      }
      const ids = new Set(list.map((source) => stringField(source, 'id')));
      for (const label of footnoteLabels(doc.body)) {
        expect(ids.has(label), `${doc.rel}: footnote [^${label}] names no source id`).toBe(true);
      }
    }
  });

  it('us1_03_values_are_linked_not_copied', () => {
    const docs = readBundle(bundleRoot);
    const values = [...justfileValues(), ...budgetValues()];
    expect(values.length).toBeGreaterThan(0);
    for (const doc of docs) {
      const text = read(doc.path);
      for (const value of values) {
        expect(containsValue(text, value), `${doc.rel} copies "${value}"`).toBe(false);
      }
    }
  });

  it('us1_04_a_section_without_a_source_says_what_is_missing', () => {
    const docs = readBundle(bundleRoot);
    const planned = plannedSources();
    for (const file of sectionFiles) {
      const doc = docs.find((item) => item.rel === `${sectionsDir}/${file}`);
      expect(doc, file).toBeDefined();
      if (doc === undefined) continue;
      const patterns = planned.get(file.slice(0, sectionNumberLength)) ?? [];
      expect(patterns.length, `planned sources of ${file}`).toBeGreaterThan(0);
      const cited = sources(doc)
        .map((source) => resolveTarget(stringField(source, 'resource'), doc.path, bundleRoot))
        .filter((target) => target.kind === 'repository')
        .map((target) => relative(repo, target.path).split(sep).join('/'));
      const citesPlanned = cited.some((path) =>
        patterns.some((pattern) => pattern.test(path) || pattern.test(`${path}/`)),
      );
      // Prose may wrap the phrase across lines.
      const statesMissing = doc.body.replace(/\s+/g, ' ').includes(noSourcePhrase);
      expect(citesPlanned || statesMissing, file).toBe(true);
    }
  });

  it('us1_05_views_use_tables_and_lists_no_diagrams', () => {
    const docs = readBundle(bundleRoot);
    for (const doc of docs) {
      expect(doc.body, `${doc.rel}: diagram fence`).not.toMatch(
        /^\s*(`{3,}|~{3,})\s*(mermaid|plantuml)/m,
      );
      expect(stripCode(doc.body), `${doc.rel}: image`).not.toMatch(/!\[[^\]]*\]\(|<img\b/i);
    }
  });

  it('us1_06_root_credits_arc42', () => {
    const root = rootIndex(readBundle(bundleRoot));
    const credit = root.frontmatter?.[creditKey];
    expect(isRecord(credit), creditKey).toBe(true);
    if (!isRecord(credit)) return;
    expect(stringField(credit, 'source')).toBe(arc42TemplateUrl);
    expect(stringField(credit, 'license')).toBe(arc42License);
  });

  it('us1_07_prose_has_no_filler_words', () => {
    const docs = readBundle(bundleRoot);
    const words = fillerWords();
    expect(words.length).toBeGreaterThan(0);
    for (const doc of docs) {
      const prose = stripCode(doc.body);
      for (const word of words) {
        const pattern = new RegExp(`\\b${escapeRegExp(word)}\\b`, 'i');
        expect(pattern.test(prose), `${doc.rel} uses "${word}"`).toBe(false);
      }
    }
  });
});
