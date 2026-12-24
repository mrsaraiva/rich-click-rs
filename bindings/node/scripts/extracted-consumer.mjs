import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const archive = path.resolve(root, '../../ffi/target/release/librich_click_ffi.a');
if (!fs.existsSync(archive)) throw new Error(`missing release archive ${archive}`);
const temporary = fs.mkdtempSync(path.join(os.tmpdir(), 'rich-click-node-consumer-'));
let tarball;
try {
  const pack = JSON.parse(execFileSync('npm', ['pack', '--json', '--ignore-scripts'], {
    cwd: root, encoding: 'utf8',
  }))[0];
  tarball = path.join(root, pack.filename);
  fs.writeFileSync(path.join(temporary, 'package.json'), `${JSON.stringify({
    private: true,
    scripts: { test: 'node consumer.js' },
    dependencies: { '@rich-click-rs/native': `file:${tarball}` },
  }, null, 2)}\n`);
  fs.writeFileSync(path.join(temporary, 'consumer.js'), `
    'use strict';
    const assert = require('node:assert/strict');
    const fs = require('node:fs');
    const path = require('node:path');
    const richClick = require('@rich-click-rs/native');
    const packageRoot = path.dirname(require.resolve('@rich-click-rs/native'));
    const bytes = Buffer.from(fs.readFileSync(path.join(packageRoot, 'examples/canonical_help.hex'), 'utf8').trim(), 'hex');
    const config = richClick.RendererConfig.defaults();
    const result = richClick.renderHelp(bytes, config);
    assert.ok(result.bytes.includes(Buffer.from('Usage')));
    assert.equal(result.receipt.outputLength, BigInt(result.bytes.length));
    config.close();
  `);
  execFileSync('npm', ['install', '--ignore-scripts'], { cwd: temporary, stdio: 'inherit' });
  const installed = path.join(temporary, 'node_modules/@rich-click-rs/native');
  execFileSync('npm', ['run', 'build', '--', `--rich_click_ffi_static=${archive}`], {
    cwd: installed, stdio: 'inherit',
  });
  execFileSync('npm', ['test'], { cwd: temporary, stdio: 'inherit' });
  process.stdout.write('Extracted package consumer passed\n');
} finally {
  if (tarball) fs.rmSync(tarball, { force: true });
  fs.rmSync(temporary, { recursive: true, force: true });
}
