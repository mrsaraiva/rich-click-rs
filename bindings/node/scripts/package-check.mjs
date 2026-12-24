import { execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const headerPath = path.join(root, 'include/rich_click.h');
const expectedHeader = '6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207';
const actualHeader = crypto.createHash('sha256').update(fs.readFileSync(headerPath)).digest('hex');
if (actualHeader !== expectedHeader) {
  throw new Error(`frozen rich_click.h drift: expected ${expectedHeader}, found ${actualHeader}`);
}
const header = fs.readFileSync(headerPath, 'utf8');
const symbols = [...header.matchAll(/^RichClickResult (rich_click_[a-z0-9_]+)\s*\(/gm)]
  .map((match) => match[1])
  .filter((name) => !name.startsWith('rich_click_test_'));
if (symbols.length !== 12 || new Set(symbols).size !== symbols.length) {
  throw new Error(`expected 12 unique frozen Rich Click symbols, found ${symbols.length}`);
}
const dryRun = JSON.parse(execFileSync('npm', ['pack', '--dry-run', '--json', '--ignore-scripts'], {
  cwd: root, encoding: 'utf8',
}))[0];
const files = dryRun.files.map((file) => file.path);
for (const forbidden of ['node_modules/', 'build/', 'coverage/', 'test/']) {
  if (files.some((file) => file.startsWith(forbidden))) {
    throw new Error(`package includes forbidden path ${forbidden}`);
  }
}
for (const required of [
  'binding.gyp', 'index.js', 'index.d.ts', 'README.md', 'LICENSE',
  'include/rich_click.h', 'src/addon.cc', 'examples/demo.js',
  'examples/canonical_help.hex', 'examples/canonical_error.hex', 'scripts/install.js',
]) {
  if (!files.includes(required)) throw new Error(`package is missing ${required}`);
}
process.stdout.write(`Package, frozen-header, and ${symbols.length}-symbol checks passed\n`);
