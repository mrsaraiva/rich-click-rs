'use strict';

const path = require('node:path');
const { Buffer } = require('node:buffer');
const crypto = require('node:crypto');
const { types: { isArrayBuffer, isArrayBufferView, isSharedArrayBuffer } } = require('node:util');

if (process.platform !== 'linux' || process.arch !== 'x64') {
  throw new Error('@rich-click-rs/native pre-v1 supports Linux x64 only');
}

const addonPath = path.join(__dirname, 'build', 'Release', 'rich_click_native.node');
let native;
try {
  native = require(addonPath);
} catch (error) {
  throw new Error(
    `Unable to load @rich-click-rs/native from ${addonPath}. Build the matching rich-click-ffi archive, then run npm run build.`,
    { cause: error },
  );
}

class RichClickError extends Error {
  constructor(message, details = {}) {
    super(message);
    this.name = 'RichClickError';
    this.code = details.code;
    this.domain = details.domain;
    this.detailCode = details.detailCode;
    this.snapshotOffset = details.snapshotOffset;
    this.fieldPath = details.fieldPath;
    this.diagnostic = details.diagnostic;
  }
}

native._configure(RichClickError);
native.ensureAbi();

const ResultCode = Object.freeze({
  Ok: 0, NullArgument: 1, InvalidArgument: 2, InvalidConfig: 3, Snapshot: 4,
  UnsupportedSnapshotVersion: 5, UnsupportedSnapshotFeature: 6, LimitExceeded: 7,
  Render: 8, Panic: 9, Unsupported: 10, InvalidState: 11, AbiMismatch: 0xffff_fffe,
});
const FailureDomain = Object.freeze({ None: 0, Argument: 1, Config: 2, Snapshot: 3, Render: 4, Panic: 5 });
const OutputMode = Object.freeze({ Plain: 1, Ansi: 2 });
const AnsiColor = Object.freeze({ Standard: 1, EightBit: 2, TrueColor: 3 });

function limit(value, name) {
  if (typeof value === 'number') {
    if (!Number.isSafeInteger(value) || value < 0) throw new RangeError(`${name} must be a non-negative safe integer`);
    return BigInt(value);
  }
  if (typeof value !== 'bigint' || value < 0n || value > 0xffff_ffff_ffff_ffffn) {
    throw new TypeError(`${name} must be an unsigned 64-bit bigint or safe integer`);
  }
  return value;
}

function uint32(value, name) {
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 0 || value > 0xffff_ffff) {
    throw new RangeError(`${name} must be an unsigned 32-bit integer`);
  }
  return value;
}

function ownedBytes(input, name = 'snapshot') {
  if (isSharedArrayBuffer(input) || isArrayBufferView(input) && isSharedArrayBuffer(input.buffer)) {
    throw new TypeError(`SharedArrayBuffer-backed ${name} input is not accepted`);
  }
  try {
    if (isArrayBuffer(input)) return Buffer.from(new Uint8Array(input)).subarray();
    if (isArrayBufferView(input)) {
      return Buffer.from(new Uint8Array(input.buffer, input.byteOffset, input.byteLength));
    }
  } catch (error) {
    throw new TypeError(`${name} input is detached or unreadable`, { cause: error });
  }
  throw new TypeError(`${name} must be Buffer, ArrayBuffer, or an ArrayBuffer view`);
}

function normalizeConfig(input) {
  if (input === null || typeof input !== 'object' || Array.isArray(input)) {
    throw new TypeError('configuration must be an object');
  }
  const output = { ...input };
  for (const key of ['width', 'height', 'outputMode', 'ansiColor']) {
    if (key in output) output[key] = uint32(output[key], key);
  }
  for (const key of [
    'maxOutputBytes', 'maxTotalBytes', 'maxRecords', 'maxFieldsPerRecord',
    'maxVectorElements', 'maxStringBytes', 'maxRecordDepth',
  ]) {
    if (key in output) output[key] = limit(output[key], key);
  }
  const known = new Set([
    'width', 'height', 'outputMode', 'ansiColor', 'maxOutputBytes', 'maxTotalBytes',
    'maxRecords', 'maxFieldsPerRecord', 'maxVectorElements', 'maxStringBytes', 'maxRecordDepth',
  ]);
  for (const key of Object.keys(output)) {
    if (!known.has(key)) throw new TypeError(`unsupported pre-v1 configuration field ${key}`);
  }
  return output;
}

class ConfigBuilder {
  #owner;
  #input = {};
  constructor() { this.#owner = native.configBuilderNew(); }
  #live() {
    if (this.#owner === null) throw new RichClickError('configuration builder is closed', { code: ResultCode.InvalidState });
    return this.#owner;
  }
  apply(input) {
    const candidate = { ...this.#input, ...normalizeConfig(input) };
    native.configBuilderApply(this.#live(), candidate);
    this.#input = candidate;
    return this;
  }
  finish() {
    const owner = native.configBuilderFinish(this.#live());
    this.#owner = null;
    return new RendererConfig(owner, INTERNAL);
  }
  close() { if (this.#owner !== null) { native.close(this.#owner); this.#owner = null; } }
}

const INTERNAL = Symbol('rich-click-rs native construction');
class RendererConfig {
  #owner;
  constructor(owner, token) {
    if (token !== INTERNAL) throw new TypeError('RendererConfig cannot be constructed directly');
    this.#owner = owner;
  }
  static defaults() { return new ConfigBuilder().finish(); }
  static from(input) { return new ConfigBuilder().apply(input).finish(); }
  _owner() {
    if (this.#owner === null) throw new RichClickError('renderer configuration is closed', { code: ResultCode.InvalidState });
    return this.#owner;
  }
  close() { if (this.#owner !== null) { native.close(this.#owner); this.#owner = null; } }
}

const SNAPSHOT_BYTES = new WeakMap();
class Snapshot {
  constructor(input) { SNAPSHOT_BYTES.set(this, ownedBytes(input)); }
  bytes() { return Buffer.from(SNAPSHOT_BYTES.get(this)); }
}

function snapshotBytes(snapshot) {
  if (snapshot instanceof Snapshot) return SNAPSHOT_BYTES.get(snapshot);
  return ownedBytes(snapshot);
}

function validateReceipt(result, operation, bytes) {
  const expectedHash = crypto.createHash('sha256').update(bytes).digest();
  if (result.receipt.operation !== operation ||
      result.receipt.outputLength !== BigInt(result.bytes.length) ||
      result.receipt.inputSha256.length !== expectedHash.length ||
      !crypto.timingSafeEqual(result.receipt.inputSha256, expectedHash)) {
    throw new RichClickError('native render receipt failed JavaScript validation', {
      code: ResultCode.AbiMismatch,
    });
  }
}

function render(operation, snapshot, config) {
  if (!(config instanceof RendererConfig)) throw new TypeError('config must be a RendererConfig');
  const bytes = snapshotBytes(snapshot);
  const result = native.render(operation, bytes, config._owner());
  validateReceipt(result, operation, bytes);
  return Object.freeze({
    bytes: Buffer.from(result.bytes),
    receipt: Object.freeze({
      operation: result.receipt.operation,
      outputMode: result.receipt.outputMode,
      inputSha256: Buffer.from(result.receipt.inputSha256),
      outputLength: result.receipt.outputLength,
      configFingerprint: result.receipt.configFingerprint,
    }),
  });
}

const api = {
  RichClickError, ResultCode, FailureDomain, OutputMode, AnsiColor,
  ConfigBuilder, RendererConfig, Snapshot,
  renderHelp: (snapshot, config) => render(1, snapshot, config),
  renderError: (snapshot, config) => render(2, snapshot, config),
  ensureAbi: native.ensureAbi,
};
if (process.env.RICH_CLICK_RS_NATIVE_TEST === '1') {
  Object.defineProperty(api, '_testing', { enumerable: false, value: Object.freeze({
    stats: native._testStats,
    malformedBuffer: native._testMalformedBuffer,
    malformedFailure: native._testMalformedFailure,
    malformedReceipt: native._testMalformedReceipt,
    malformedErrorTransaction: native._testMalformedErrorTransaction,
    malformedReceiptHash: () => validateReceipt({
      bytes: Buffer.alloc(4),
      receipt: { operation: 1, outputLength: 4n, inputSha256: Buffer.alloc(32, 0xff) },
    }, 1, Buffer.from('test')),
  }) });
}
module.exports = Object.freeze(api);
