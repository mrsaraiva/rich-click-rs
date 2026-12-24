'use strict';

const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const richClick = require('..');

function fixture(name) {
  return Buffer.from(fs.readFileSync(path.join(__dirname, `../examples/${name}.hex`), 'utf8').trim(), 'hex');
}

test('canonical Help and Error snapshots render with authoritative receipts', () => {
  const config = richClick.RendererConfig.from({ width: 88, outputMode: richClick.OutputMode.Plain });
  const cases = [
    [richClick.renderHelp, fixture('canonical_help'), 1],
    [richClick.renderError, fixture('canonical_error'), 2],
  ];
  for (const [render, bytes, operation] of cases) {
    const result = render(bytes, config);
    assert.ok(result.bytes.length > 0);
    assert.equal(result.receipt.operation, operation);
    assert.equal(result.receipt.outputMode, richClick.OutputMode.Plain);
    assert.equal(result.receipt.outputLength, BigInt(result.bytes.length));
    assert.equal(result.receipt.inputSha256.toString('hex'), crypto.createHash('sha256').update(bytes).digest('hex'));
    assert.equal(typeof result.receipt.configFingerprint, 'bigint');
  }
  config.close();
});

test('plain and ANSI output modes are explicit and copied', () => {
  const bytes = fixture('canonical_help');
  const plainConfig = richClick.RendererConfig.defaults();
  const ansiConfig = richClick.RendererConfig.from({
    outputMode: richClick.OutputMode.Ansi,
    ansiColor: richClick.AnsiColor.EightBit,
  });
  const plain = richClick.renderHelp(bytes, plainConfig);
  const ansi = richClick.renderHelp(bytes, ansiConfig);
  assert.equal(plain.bytes.includes(Buffer.from('\x1b[')), false);
  assert.equal(ansi.bytes.includes(Buffer.from('\x1b[')), true);
  assert.notEqual(plain.receipt.configFingerprint, ansi.receipt.configFingerprint);
  const copy = plain.bytes;
  copy.fill(0);
  assert.ok(richClick.renderHelp(bytes, plainConfig).bytes.some((byte) => byte !== 0));
  plainConfig.close();
  ansiConfig.close();
});

test('Snapshot owns private copies and rejects SharedArrayBuffer backing', () => {
  const source = fixture('canonical_help');
  const snapshot = new richClick.Snapshot(source);
  const expected = snapshot.bytes();
  source.fill(0);
  assert.deepEqual(snapshot.bytes(), expected);
  const copy = snapshot.bytes();
  copy.fill(9);
  assert.deepEqual(snapshot.bytes(), expected);
  if (typeof SharedArrayBuffer !== 'undefined') {
    assert.throws(() => new richClick.Snapshot(new Uint8Array(new SharedArrayBuffer(8))), /SharedArrayBuffer/);
    const original = globalThis.SharedArrayBuffer;
    try {
      globalThis.SharedArrayBuffer = class FakeSharedArrayBuffer {};
      assert.throws(() => new richClick.Snapshot(Buffer.from(new original(8))), /SharedArrayBuffer/);
    } finally {
      globalThis.SharedArrayBuffer = original;
    }
  }
});

test('detached ArrayBuffer inputs are rejected before native entry', () => {
  const source = new ArrayBuffer(16);
  structuredClone(source, { transfer: [source] });
  assert.equal(source.byteLength, 0);
  assert.throws(() => new richClick.Snapshot(source), /detached|unreadable/);
});

test('structured snapshot failures preserve stable native metadata', () => {
  const config = richClick.RendererConfig.defaults();
  assert.throws(
    () => richClick.renderHelp(Buffer.from('not a snapshot'), config),
    (error) => error instanceof richClick.RichClickError &&
      error.code === richClick.ResultCode.Snapshot &&
      error.domain === richClick.FailureDomain.Snapshot &&
      typeof error.detailCode === 'number' &&
      typeof error.snapshotOffset === 'bigint' &&
      typeof error.fieldPath === 'string' &&
      typeof error.diagnostic === 'string',
  );
  config.close();
});

test('configuration is validated natively without coercion or deferred fields', () => {
  assert.throws(() => richClick.RendererConfig.from({ width: 0 }), /result 7/);
  assert.throws(() => richClick.RendererConfig.from({ outputMode: 99 }), /result 2/);
  assert.throws(() => richClick.RendererConfig.from({ width: '80' }), /unsigned 32-bit/);
  assert.throws(() => richClick.RendererConfig.from({ theme: 'nord' }), /unsupported pre-v1/);
  assert.throws(() => richClick.RendererConfig.from({ maxOutputBytes: -1n }), /unsigned 64-bit/);
});

test('builder applications compose before producing an immutable config', () => {
  const config = new richClick.ConfigBuilder()
    .apply({ width: 72 })
    .apply({ outputMode: richClick.OutputMode.Ansi })
    .finish();
  const result = richClick.renderHelp(fixture('canonical_help'), config);
  assert.equal(result.receipt.outputMode, richClick.OutputMode.Ansi);
  assert.ok(result.bytes.includes(Buffer.from('\x1b[')));
  config.close();
});

test('limits fail with a structured limit result', () => {
  const config = richClick.RendererConfig.from({ maxOutputBytes: 8n });
  assert.throws(
    () => richClick.renderHelp(fixture('canonical_help'), config),
    (error) => error instanceof richClick.RichClickError && error.code === richClick.ResultCode.LimitExceeded,
  );
  config.close();
});

test('closed owners reject reuse and close is idempotent', () => {
  const builder = new richClick.ConfigBuilder();
  builder.close();
  builder.close();
  assert.throws(() => builder.apply({ width: 80 }), /closed/);
  const config = richClick.RendererConfig.defaults();
  config.close();
  config.close();
  assert.throws(() => richClick.renderHelp(fixture('canonical_help'), config), /closed/);
  assert.throws(() => new richClick.RendererConfig(), /cannot be constructed directly/);
});

test('malformed native ownership and render receipts fail closed', () => {
  const probes = [
    richClick._testing.malformedBuffer,
    richClick._testing.malformedFailure,
    richClick._testing.malformedReceiptHash,
    ...[0, 1, 2, 3].map((kind) => () => richClick._testing.malformedReceipt(kind)),
    ...[0, 1, 2, 3].map((kind) => () => richClick._testing.malformedErrorTransaction(kind)),
  ];
  for (const probe of probes) {
    assert.throws(
      probe,
      (error) => error instanceof richClick.RichClickError &&
        error.code === richClick.ResultCode.AbiMismatch,
    );
  }
});
