import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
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

// ---------------------------------------------------------------------------------------------
// User Story 2: agents read and update the documentation as an OKF bundle.

const fixtureRoot = resolve(new URL('fixtures/lifecycle/', import.meta.url).pathname);
const validateReport = join(repo, 'target/docs-check/validate.txt');
const conformantLine = 'The bundle is conformant.';
const okfVersion = '0.3';
const bundleLicense = 'LicenseRef-Proprietary';
const conceptTypesHeader = 'Type';
const typeColumn = 0;
const directoryColumn = 1;
const humanScheme = 'human:';
const deprecated = 'deprecated';
const specsDir = 'specs';
const researchFile = 'research.md';
const specFile = 'spec.md';
const stackHeader = 'Concern';
const stackColumn = 0;
const principleHeading = /^### ([IVXLC]+)\. (.+?)(?: \(.*\))?$/gm;
const researchHeading = /^## R(\d+)\b/gm;
const featureFolder = /^(\d{3})-[a-z0-9-]+$/;
const moduleDeclaration = /^\s*(?:pub(?:\([a-z]+\))? )?mod ([a-z_][a-z0-9_]*);/gm;
const crateRoot = 'lib.rs';
const buildingBlocksDir = 'building-blocks';
// A level-1 file is <directory>/<name>.md: two path parts.
const level1Depth = 2;
const level2Crates = ['domain', 'api', 'repository'];
const skillsDir = '.claude/skills';
const okfLicenseCopy = '.claude/skills/OKF-LICENSE.md';
const okfLicenseSha256 = '8c6db340475136df3c1201d458fa5755698eace76e510471ecc9d857d6083dac';

/** Files of `skills/okf-*` at OKF commit 527e81a, with their SHA-256 (research R4). */
const okfSkillFiles: Record<string, string> = {
  'okf-consume/SKILL.md': '52c247fb545ce0a5441afd6cd45d72410c7a71a0bd12372c9d2c2c23351eba7e',
  'okf-consume/references/trust.md':
    'a98fdcd29f6255c497fa17f353e743fda8baea08b7b4a6538da27b32c815c12f',
  'okf-consume/scripts/scan.py': '18b3d9914faa0248ad6d3dff255cd9c27959c819228ed099b5ffb41be7057e6d',
  'okf-generate/SKILL.md': 'ac0b0105b71b300c2c2a75d36846b0aeeb14630d5c4a2db98cec3563ee98d0af',
  'okf-generate/references/attested-computations.md':
    'f5b850051dd162605f07efed162adcbd1e203a65105e16a65e94011d10d3a238',
  'okf-generate/references/frontmatter.md':
    '09cf7e1c93faa98d4acb99101758b0f5c75a629706810be15e682e68dab187b1',
  'okf-generate/references/migration.md':
    '3892182f93cfbf0457b3234ee09ed07c06fb2defc6360a1a4b1c84a913b09179',
  'okf-generate/references/templates.md':
    '55ef992ec10fad7760131c7c6cdd5f9aa4d8c7d1eaea25b6f639f98807ca8f04',
  'okf-generate/scripts/validate.py':
    '7f92df7d6a2118a5b7e5c388aa97de48f6ad31b942abc9e2fc7d344830661f49',
};

/** Lowercase name part of a file: words joined by `-` (level-2 blocks keep the Rust `_`). */
const slugPart = '[a-z0-9]+(?:-[a-z0-9]+)*';

/** The file-name rule of each type of the `data-model.md` "Concept types" table. */
const fileNameRules: Record<string, RegExp> = {
  'arc42 Section': new RegExp(`^sections/\\d{2}-${slugPart}\\.md$`),
  'Building Block': new RegExp(
    `^building-blocks/(?:${slugPart}|(?:${level2Crates.join('|')})/[a-z][a-z0-9_]*)\\.md$`,
  ),
  'Runtime Scenario': new RegExp(`^runtime/${slugPart}\\.md$`),
  'Deployment Node': new RegExp(`^deployment/${slugPart}\\.md$`),
  'Cross-cutting Concept': new RegExp(`^cross-cutting/${slugPart}\\.md$`),
  'Architecture Decision': new RegExp(`^decisions/(?:\\d{3}-r\\d+|stack-${slugPart})\\.md$`),
  'Quality Scenario': new RegExp(`^quality/${slugPart}\\.md$`),
  Risk: new RegExp(`^risks/${slugPart}\\.md$`),
  'Glossary Term': new RegExp(`^glossary/${slugPart}\\.md$`),
  'Constitution Principle': new RegExp(`^principles/[ivxlc]+-${slugPart}\\.md$`),
  Feature: new RegExp(`^features/\\d{3}-${slugPart}\\.md$`),
};

/** The arc42 section that holds each element type (FR-002). */
const sectionOfType: Record<string, string> = {
  'Building Block': '05-building-block-view.md',
  'Runtime Scenario': '06-runtime-view.md',
  'Deployment Node': '07-deployment-view.md',
  'Cross-cutting Concept': '08-cross-cutting-concepts.md',
  'Architecture Decision': '09-architecture-decisions.md',
  'Quality Scenario': '10-quality-requirements.md',
  Risk: '11-risks-and-technical-debts.md',
  'Glossary Term': '12-glossary.md',
};

type TrustTier = 'unverified' | 'machine-confirmed' | 'human-reviewed';

function sha256(path: string): string {
  return createHash('sha256').update(readFileSync(path)).digest('hex');
}

function filesUnder(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true })
    .flatMap((entry) => {
      const path = join(dir, entry.name);
      return entry.isDirectory() ? filesUnder(path) : [path];
    })
    .sort();
}

function slug(text: string): string {
  return text
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');
}

function timestamp(value: unknown): number | null {
  if (value instanceof Date) return value.getTime();
  if (typeof value !== 'string') return null;
  const time = Date.parse(value);
  return Number.isNaN(time) ? null : time;
}

/** The trust tier by OKF §5.3: only events at or after `generated.at` count. */
function trustTier(frontmatter: Frontmatter | null): TrustTier {
  const generated = frontmatter?.generated;
  const generatedAt = isRecord(generated) ? timestamp(generated.at) : null;
  const events = Array.isArray(frontmatter?.verified) ? frontmatter.verified.filter(isRecord) : [];
  const current = events.filter((event) => {
    if (generatedAt === null) return true;
    const at = timestamp(event.at);
    return at !== null && at >= generatedAt;
  });
  if (current.length === 0) return 'unverified';
  return current.some((event) => stringField(event, 'by').startsWith(humanScheme))
    ? 'human-reviewed'
    : 'machine-confirmed';
}

/** Absolute paths of the concepts a doc links to in its body. */
function conceptLinks(doc: Doc, root: string): Set<string> {
  return new Set(
    bodyLinks(doc.body)
      .map((target) => resolveTarget(target, doc.path, root))
      .filter((target) => target.kind === 'concept')
      .map((target) => target.path),
  );
}

/** Types and directories of the `data-model.md` "Concept types" table. */
function conceptTypes(): Map<string, string> {
  const rows = tableRows(read(join(repo, dataModelPath)), conceptTypesHeader);
  return new Map(
    rows.map((row) => [
      (row[typeColumn] ?? '').replace(/`/g, ''),
      (row[directoryColumn] ?? '').replace(/[`/]/g, ''),
    ]),
  );
}

function docAt(docs: Doc[], rel: string): Doc | undefined {
  return docs.find((doc) => doc.rel === rel);
}

function specFolders(): string[] {
  return readdirSync(join(repo, specsDir), { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && featureFolder.test(entry.name))
    .map((entry) => entry.name)
    .sort();
}

/** Expect a concept of `type` at `rel` whose links or sources include `record`. */
function expectLinkedConcept(docs: Doc[], rel: string, type: string, record: string): void {
  const doc = docAt(docs, rel);
  expect(doc, `${rel} does not exist (it records ${record})`).toBeDefined();
  if (doc === undefined) return;
  expect(stringField(doc.frontmatter, 'type'), `${rel}: type`).toBe(type);
  const linked = bodyLinks(doc.body)
    .map((target) => resolveTarget(target, doc.path, bundleRoot))
    .filter((target) => target.kind === 'repository')
    .map((target) => relative(repo, target.path).split(sep).join('/'));
  expect(linked, `${rel} links ${record}`).toContain(record);
}

describe('User Story 2: agents read and update the documentation as an OKF bundle', () => {
  it('us2_01_bundle_conforms_to_okf_v0_3', () => {
    expect(existsSync(validateReport), 'run `just docs-check`: no validator report').toBe(true);
    const report = read(validateReport);
    expect(report).toContain(conformantLine);
    expect(report).toMatch(/\b0 errors, 0 warnings\b/);
  });

  it('us2_02_root_has_version_title_scope_license_and_index', () => {
    const docs = readBundle(bundleRoot);
    const root = rootIndex(docs);
    expect(root.frontmatter?.okf_version).toBe(okfVersion);
    expect(stringField(root.frontmatter, 'title')).not.toBe('');
    expect(stringField(root.frontmatter, 'description')).toMatch(/\. Use it for .+\.$/);
    expect(root.frontmatter?.license).toBe(bundleLicense);
    const dirs = new Set(docs.map((doc) => dirname(doc.path)));
    for (const dir of dirs) {
      const rel = relative(bundleRoot, dir).split(sep).join('/') || '.';
      const index = docs.find((doc) => doc.path === join(dir, 'index.md'));
      expect(index, `${rel}/index.md`).toBeDefined();
      if (index === undefined) continue;
      if (dir !== bundleRoot) expect(index.frontmatter, `${rel}/index.md: frontmatter`).toBeNull();
      const lines = index.body.split('\n');
      const expected = new Set<string>();
      for (const doc of docs.filter((item) => dirname(item.path) === dir && isConcept(item))) {
        const file = basename(doc.path);
        expected.add(doc.path);
        const entry = `* [${stringField(doc.frontmatter, 'title')}](${file}) - ${stringField(doc.frontmatter, 'description')}`;
        expect(lines, `${rel}/index.md: entry for ${file}`).toContain(entry);
      }
      const subdirs = readdirSync(dir, { withFileTypes: true }).filter((entry) =>
        entry.isDirectory(),
      );
      for (const sub of subdirs) {
        expected.add(join(dir, sub.name, 'index.md'));
        const prefix = `* [${sub.name}](${sub.name}/index.md) - `;
        const entry = lines.find((line) => line.startsWith(prefix));
        expect(entry, `${rel}/index.md: entry for ${sub.name}/`).toBeDefined();
        expect(entry?.slice(prefix.length).trim(), `${rel}/index.md: ${sub.name}/`).not.toBe('');
      }
      const linked = new Set(
        bodyLinks(index.body).map((target) => resolveTarget(target, index.path, bundleRoot).path),
      );
      expect([...linked].sort(), `${rel}/index.md lists exactly its files`).toEqual(
        [...expected].sort(),
      );
    }
  });

  it('us2_03_each_concept_has_type_title_description_sources_generated', () => {
    const docs = readBundle(bundleRoot).filter(isConcept);
    const types = conceptTypes();
    expect(types.size).toBeGreaterThan(0);
    for (const type of types.keys()) {
      expect(
        docs.some((doc) => stringField(doc.frontmatter, 'type') === type),
        `no concept of type ${type}`,
      ).toBe(true);
    }
    for (const doc of docs) {
      for (const key of ['type', 'title', 'description']) {
        expect(stringField(doc.frontmatter, key), `${doc.rel}: ${key}`).not.toBe('');
      }
      const generated = doc.frontmatter?.generated;
      expect(
        isRecord(generated) && stringField(generated, 'by') !== '',
        `${doc.rel}: generated.by`,
      ).toBe(true);
      expect(
        isRecord(generated) && timestamp(generated.at) !== null,
        `${doc.rel}: generated.at`,
      ).toBe(true);
      const list = sources(doc);
      expect(list.length, `${doc.rel}: sources`).toBeGreaterThan(0);
      for (const source of list) {
        for (const key of ['id', 'resource', 'title']) {
          expect(stringField(source, key), `${doc.rel}: sources[].${key}`).not.toBe('');
        }
      }
      // One sentence: one line, and its only period (outside code spans) ends it.
      const description = stringField(doc.frontmatter, 'description').replace(/`[^`]*`/g, '');
      expect(description, `${doc.rel}: description is one line`).not.toMatch(/\n/);
      expect(description.endsWith('.'), `${doc.rel}: description ends with a period`).toBe(true);
      expect(description.split('.').length - 1, `${doc.rel}: description has one period`).toBe(1);
    }
  });

  it('us2_04_unconfirmed_concept_is_unverified', () => {
    const fixture = readBundle(fixtureRoot);
    const unverified = docAt(fixture, 'unverified.md');
    const reviewed = docAt(fixture, 'reviewed.md');
    if (unverified === undefined || reviewed === undefined)
      throw new Error('fixture is incomplete');
    expect(trustTier(unverified.frontmatter)).toBe('unverified');
    // The same reviewed concept without its current event: only history remains.
    const generatedAt = timestamp(
      isRecord(reviewed.frontmatter?.generated) ? reviewed.frontmatter.generated.at : null,
    );
    const events = Array.isArray(reviewed.frontmatter?.verified)
      ? reviewed.frontmatter.verified.filter(isRecord)
      : [];
    const history = events.filter((event) => {
      const at = timestamp(event.at);
      return generatedAt !== null && at !== null && at < generatedAt;
    });
    expect(history.length, 'reviewed.md keeps an older event').toBeGreaterThan(0);
    expect(history.length, 'reviewed.md has a current event').toBeLessThan(events.length);
    expect(trustTier({ ...reviewed.frontmatter, verified: history })).toBe('unverified');
  });

  it('us2_05_confirmed_concept_is_human_reviewed', () => {
    const reviewed = docAt(readBundle(fixtureRoot), 'reviewed.md');
    if (reviewed === undefined) throw new Error('fixture reviewed.md does not exist');
    expect(trustTier(reviewed.frontmatter)).toBe('human-reviewed');
    for (const doc of readBundle(bundleRoot).filter(isConcept)) {
      const events = Array.isArray(doc.frontmatter?.verified)
        ? doc.frontmatter.verified.filter(isRecord)
        : [];
      for (const event of events) {
        expect(stringField(event, 'by'), `${doc.rel}: verified actor`).toMatch(/^human:\S+$/);
      }
    }
  });

  it('us2_06_okf_skills_are_the_pinned_copies', () => {
    const root = join(repo, skillsDir);
    const copied = ['okf-consume', 'okf-generate'].flatMap((skill) => {
      const dir = join(root, skill);
      return existsSync(dir) ? filesUnder(dir) : [];
    });
    expect(copied.map((path) => relative(root, path).split(sep).join('/'))).toEqual(
      Object.keys(okfSkillFiles).sort(),
    );
    for (const [file, hash] of Object.entries(okfSkillFiles)) {
      expect(sha256(join(root, file)), `${skillsDir}/${file} differs from OKF 527e81a`).toBe(hash);
    }
    const license = join(repo, okfLicenseCopy);
    expect(existsSync(license), okfLicenseCopy).toBe(true);
    if (existsSync(license)) expect(sha256(license), okfLicenseCopy).toBe(okfLicenseSha256);
  });

  it('us2_07_retired_concept_is_deprecated_and_links_its_replacement', () => {
    for (const root of [bundleRoot, fixtureRoot]) {
      const docs = readBundle(root).filter(isConcept);
      const retired = docs.filter((doc) => doc.frontmatter?.status === deprecated);
      if (root === fixtureRoot)
        expect(retired.length, 'fixture has a deprecated concept').toBeGreaterThan(0);
      for (const doc of retired) {
        const field = stringField(doc.frontmatter, 'superseded_by');
        expect(field, `${doc.rel}: superseded_by`).not.toBe('');
        const target = resolveTarget(field, doc.path, root);
        expect(target.kind, `${doc.rel}: superseded_by is a concept`).toBe('concept');
        expect(existsSync(target.path), `${doc.rel}: ${field} exists`).toBe(true);
        expect(conceptLinks(doc, root).has(target.path), `${doc.rel}: body links ${field}`).toBe(
          true,
        );
      }
      for (const doc of docs) {
        for (const source of sources(doc)) {
          const target = resolveTarget(stringField(source, 'resource'), doc.path, root);
          if (target.kind !== 'concept') continue;
          expect(
            conceptLinks(doc, root).has(target.path),
            `${doc.rel}: body links source ${stringField(source, 'resource')}`,
          ).toBe(true);
        }
      }
    }
  });

  it('us2_08_building_blocks_follow_arc42_levels', () => {
    const docs = readBundle(bundleRoot);
    const concepts = docs.filter(isConcept);
    const types = conceptTypes();
    expect(Object.keys(fileNameRules).sort(), 'file-name rules cover the data-model types').toEqual(
      [...types.keys()].sort(),
    );
    for (const doc of concepts) {
      const type = stringField(doc.frontmatter, 'type');
      expect(types.has(type), `${doc.rel}: type "${type}" is not in data-model.md`).toBe(true);
      expect(doc.rel.split('/')[0], `${doc.rel}: directory of ${type}`).toBe(types.get(type));
      expect(
        fileNameRules[type]?.test(doc.rel) ?? false,
        `${doc.rel}: file name rule of ${type}`,
      ).toBe(true);
    }
    // Level 2: one concept per module that `lib.rs` declares, each part of its level-1 block.
    for (const crate of level2Crates) {
      const lib = read(join(repo, 'crates', crate, 'src', crateRoot));
      const modules = [...lib.matchAll(moduleDeclaration)].flatMap((m) =>
        m[1] === undefined ? [] : [m[1]],
      );
      const present = concepts
        .filter((doc) => doc.rel.startsWith(`${buildingBlocksDir}/${crate}/`))
        .map((doc) => basename(doc.rel, '.md'));
      expect(present.sort(), `level-2 blocks of ${crate}`).toEqual(modules.sort());
      for (const module of modules) {
        const doc = docAt(docs, `${buildingBlocksDir}/${crate}/${module}.md`);
        if (doc === undefined) continue;
        expect(
          conceptLinks(doc, bundleRoot).has(join(bundleRoot, buildingBlocksDir, `${crate}.md`)),
          `${doc.rel} links its level-1 block ${crate}.md`,
        ).toBe(true);
      }
    }
    const nested = concepts.filter((doc) => doc.rel.split('/').length > level1Depth);
    for (const doc of nested) {
      expect(
        level2Crates.map((crate) => `${buildingBlocksDir}/${crate}`),
        `${doc.rel}: level 2 only under domain, api, repository`,
      ).toContain(dirname(doc.rel));
    }
    // Each element links to its section; each section links to each element of its type.
    for (const [type, file] of Object.entries(sectionOfType)) {
      const sectionPath = join(bundleRoot, sectionsDir, file);
      const section = docs.find((doc) => doc.path === sectionPath);
      if (section === undefined) throw new Error(`${file} does not exist`);
      const held = conceptLinks(section, bundleRoot);
      for (const doc of concepts.filter((item) => stringField(item.frontmatter, 'type') === type)) {
        expect(conceptLinks(doc, bundleRoot).has(sectionPath), `${doc.rel} links ${file}`).toBe(
          true,
        );
        expect(held.has(doc.path), `${file} links ${doc.rel}`).toBe(true);
      }
    }
  });

  it('us2_09_each_decision_links_its_record', () => {
    const docs = readBundle(bundleRoot);
    for (const folder of specFolders()) {
      const record = `${specsDir}/${folder}/${researchFile}`;
      if (!existsSync(join(repo, record))) continue;
      const number = featureFolder.exec(folder)?.[1] ?? '';
      for (const match of read(join(repo, record)).matchAll(researchHeading)) {
        expectLinkedConcept(
          docs,
          `decisions/${number}-r${match[1] ?? ''}.md`,
          'Architecture Decision',
          record,
        );
      }
    }
    const stack = tableRows(read(join(repo, constitutionPath)), stackHeader);
    expect(stack.length).toBeGreaterThan(0);
    for (const row of stack) {
      const concern = slug(row[stackColumn] ?? '');
      expectLinkedConcept(
        docs,
        `decisions/stack-${concern}.md`,
        'Architecture Decision',
        constitutionPath,
      );
    }
  });

  it('us2_10_each_principle_and_feature_has_a_concept', () => {
    const docs = readBundle(bundleRoot);
    const principles = [...read(join(repo, constitutionPath)).matchAll(principleHeading)];
    expect(principles.length).toBeGreaterThan(0);
    for (const [, numeral = '', name = ''] of principles) {
      const file = `principles/${numeral.toLowerCase()}-${slug(name)}.md`;
      expectLinkedConcept(docs, file, 'Constitution Principle', constitutionPath);
    }
    const folders = specFolders();
    expect(folders.length).toBeGreaterThan(0);
    for (const folder of folders) {
      expectLinkedConcept(
        docs,
        `features/${folder}.md`,
        'Feature',
        `${specsDir}/${folder}/${specFile}`,
      );
    }
    const featureDocs = docs.filter((doc) => stringField(doc.frontmatter, 'type') === 'Feature');
    expect(
      featureDocs.map((doc) => basename(doc.rel, '.md')).sort(),
      'no Feature without a spec folder',
    ).toEqual(folders);
  });
});

// ---------------------------------------------------------------------------------------------
// User Story 3: explore the architecture as a knowledge graph.

const graphCommand = 'run `just docs-graph`';
const vizFile = 'viz.html';
const vizPath = join(bundleRoot, vizFile);
const lifecycleVizPath = join(repo, 'target/docs-graph/lifecycle-viz.html');
// The viewer template writes the graph as one line: `window.BUNDLE = <JSON>;`.
const bundlePrefix = 'window.BUNDLE = ';
// Defaults of the viewer `generator.py` `_walk_concepts` for an absent key.
const viewerStatus = 'stable';
const nodeFields = ['type', 'description', 'tags', 'status', 'generated', 'verified', 'sources'];
const fixtureTiers: TrustTier[] = ['human-reviewed', 'unverified'];

interface VizEdge {
  source: string;
  target: string;
}

/** The graph data of the viewer (`generator.py` `_build_graph`). */
interface VizBundle {
  nodes: Frontmatter[];
  edges: VizEdge[];
  bodies: Frontmatter;
  types: unknown[];
}

/** The JSON after `window.BUNDLE =` in a page of the viewer. */
function readViz(path: string): VizBundle {
  if (!existsSync(path)) throw new Error(`${relative(repo, path)} does not exist: ${graphCommand}`);
  const line = read(path)
    .split('\n')
    .find((text) => text.startsWith(bundlePrefix));
  if (line === undefined) throw new Error(`${relative(repo, path)} has no ${bundlePrefix}`);
  const data: unknown = JSON.parse(line.slice(bundlePrefix.length).replace(/;\s*$/, ''));
  if (!isRecord(data)) throw new Error(`${relative(repo, path)}: graph is not an object`);
  const list = (key: string): unknown[] => {
    const value = data[key];
    if (!Array.isArray(value)) throw new Error(`${relative(repo, path)}: ${key} is not a list`);
    return value;
  };
  const inner = (item: unknown): Frontmatter =>
    isRecord(item) && isRecord(item.data) ? item.data : {};
  const bodies = data.bodies;
  return {
    nodes: list('nodes').map(inner),
    edges: list('edges')
      .map(inner)
      .map((edge) => ({
        source: stringField(edge, 'source'),
        target: stringField(edge, 'target'),
      })),
    bodies: isRecord(bodies) ? bodies : {},
    types: list('types'),
  };
}

/** The concept id: the path from the bundle root without `.md` (`generator.py`). */
function conceptId(doc: Doc): string {
  return doc.rel.replace(/\.md$/, '');
}

/** The body as the viewer reads it: no first empty line, no last line break. */
function viewerBody(doc: Doc): string {
  return doc.body.replace(/^\n/, '').replace(/\n$/, '');
}

/** The frontmatter values that a node shows, with the viewer defaults for an absent key. */
function expectedNodeFields(frontmatter: Frontmatter | null): Frontmatter {
  const fm = frontmatter ?? {};
  const list = (value: unknown): Frontmatter[] => {
    if (isRecord(value)) return [value];
    return Array.isArray(value) ? value.filter(isRecord) : [];
  };
  return {
    type: stringField(fm, 'type'),
    description: stringField(fm, 'description'),
    tags: Array.isArray(fm.tags) ? fm.tags.map(String) : [],
    status: stringField(fm, 'status') || viewerStatus,
    generated: isRecord(fm.generated) ? fm.generated : {},
    verified: list(fm.verified),
    sources: list(fm.sources),
  };
}

function nodesById(viz: VizBundle): Map<string, Frontmatter> {
  return new Map(viz.nodes.map((node) => [stringField(node, 'id'), node]));
}

function htmlFiles(dir: string): string[] {
  return filesUnder(dir).filter((path) => path.endsWith('.html'));
}

describe('User Story 3: explore the architecture as a knowledge graph', () => {
  it('us3_01_each_concept_is_one_node_with_its_type', () => {
    const concepts = readBundle(bundleRoot).filter(isConcept);
    const viz = readViz(vizPath);
    const ids = viz.nodes.map((node) => stringField(node, 'id'));
    expect(ids.sort(), 'node ids').toEqual(concepts.map(conceptId).sort());
    const nodes = nodesById(viz);
    for (const doc of concepts) {
      expect(stringField(nodes.get(conceptId(doc)), 'type'), `${doc.rel}: node type`).toBe(
        stringField(doc.frontmatter, 'type'),
      );
    }
    const types = [...new Set(concepts.map((doc) => stringField(doc.frontmatter, 'type')))].sort();
    expect(viz.types, 'type filter').toEqual(types);
  });

  it('us3_02_selected_node_has_frontmatter_text_and_links', () => {
    const concepts = readBundle(bundleRoot).filter(isConcept);
    const viz = readViz(vizPath);
    const nodes = nodesById(viz);
    const idOfPath = new Map(concepts.map((doc) => [doc.path, conceptId(doc)]));
    const expectedEdges: string[] = [];
    for (const doc of concepts) {
      const id = conceptId(doc);
      const node = nodes.get(id);
      expect(node, `${doc.rel}: node`).toBeDefined();
      if (node === undefined) continue;
      const expected = expectedNodeFields(doc.frontmatter);
      for (const key of nodeFields) {
        expect(node[key], `${doc.rel}: node ${key}`).toEqual(expected[key]);
      }
      expect(node.label, `${doc.rel}: node label`).toBe(stringField(doc.frontmatter, 'title'));
      expect(viz.bodies[id], `${doc.rel}: body`).toBe(viewerBody(doc));
      for (const path of conceptLinks(doc, bundleRoot)) {
        const target = idOfPath.get(path);
        if (target !== undefined && target !== id) expectedEdges.push(`${id} -> ${target}`);
      }
    }
    const edges = viz.edges.map((edge) => `${edge.source} -> ${edge.target}`);
    expect(edges.sort(), 'edges are the links between concepts').toEqual(expectedEdges.sort());
  });

  it('us3_03_nodes_carry_search_and_filter_fields', () => {
    const concepts = readBundle(bundleRoot).filter(isConcept);
    const nodes = nodesById(readViz(vizPath));
    for (const doc of concepts) {
      const node = nodes.get(conceptId(doc));
      expect(stringField(node, 'id'), `${doc.rel}: id`).toBe(conceptId(doc));
      expect(stringField(node, 'label'), `${doc.rel}: label`).toBe(
        stringField(doc.frontmatter, 'title'),
      );
      expect(stringField(node, 'type'), `${doc.rel}: type`).not.toBe('');
      expect(Array.isArray(node?.tags), `${doc.rel}: tags`).toBe(true);
    }
  });

  it('us3_04_visualize_writes_one_html_file_in_the_bundle_root', () => {
    expect(
      htmlFiles(bundleRoot).map((path) => relative(bundleRoot, path)),
      `${graphCommand}: one page`,
    ).toEqual([vizFile]);
    const pages: [string, string][] = [
      [bundleRoot, vizPath],
      [fixtureRoot, lifecycleVizPath],
    ];
    for (const [root, page] of pages) {
      const nodes = nodesById(readViz(page));
      for (const doc of readBundle(root).filter(isConcept)) {
        expect(
          stringField(nodes.get(conceptId(doc)), 'trust_tier'),
          `${relative(repo, page)}: ${doc.rel} trust tier`,
        ).toBe(trustTier(doc.frontmatter));
      }
    }
    const tiers = readViz(lifecycleVizPath).nodes.map((node) => stringField(node, 'trust_tier'));
    expect([...new Set(tiers)].sort(), 'fixture tiers').toEqual(fixtureTiers);
  });
});

// ---------------------------------------------------------------------------------------------
// User Story 4: the documentation does not drift from the code.

const vizRel = `${relative(repo, bundleRoot)}/${vizFile}`;
const driftRule =
  'If a change alters an element that a concept describes: update that concept in the same change';
const okfGenerateDir = '.claude/skills/okf-generate';
const keepTextRule = /an agent keeps the text and frontmatter keys that it did not write/i;

function git(args: string[]): { status: number | null; stdout: string } {
  const result = spawnSync('git', args, { cwd: repo, encoding: 'utf8' });
  return { status: result.status, stdout: result.stdout };
}

describe('User Story 4: the documentation does not drift from the code', () => {
  it('us4_04_a_committed_graph_view_fails_the_check', () => {
    const tracked = git(['ls-files', '--', relative(repo, bundleRoot)]).stdout.split('\n');
    expect(
      tracked.filter((path) => basename(path) === vizFile),
      `${vizRel} is generated: remove it from git (git rm --cached ${vizRel})`,
    ).toEqual([]);
    expect(git(['check-ignore', '--quiet', vizRel]).status, `.gitignore must list ${vizRel}`).toBe(
      0,
    );
  });

  it('us4_05_agents_md_holds_the_drift_rule', () => {
    const text = read(join(repo, agentsPath)).replace(/\s+/g, ' ');
    expect(text.includes(driftRule), `${agentsPath}: drift rule`).toBe(true);
    expect(text.includes(okfGenerateDir), `${agentsPath}: ${okfGenerateDir}`).toBe(true);
    expect(keepTextRule.test(text), `${agentsPath}: keep-text rule`).toBe(true);
  });
});
