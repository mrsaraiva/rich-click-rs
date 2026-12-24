/// Linux x64 source package for the rich-click-rs pre-v1 snapshot renderer ABI.
export class RichClickError extends Error {
  readonly code?: number;
  readonly domain?: number;
  readonly detailCode?: number;
  readonly snapshotOffset?: bigint;
  readonly fieldPath?: string;
  readonly diagnostic?: string;
}
export const ResultCode: Readonly<Record<string, number>>;
export const FailureDomain: Readonly<Record<string, number>>;
export const OutputMode: Readonly<{ Plain: 1; Ansi: 2 }>;
export const AnsiColor: Readonly<{ Standard: 1; EightBit: 2; TrueColor: 3 }>;
export type UInt64 = number | bigint;
export interface ConfigInput {
  width?: number;
  height?: number;
  outputMode?: 1 | 2;
  ansiColor?: 1 | 2 | 3;
  maxOutputBytes?: UInt64;
  maxTotalBytes?: UInt64;
  maxRecords?: UInt64;
  maxFieldsPerRecord?: UInt64;
  maxVectorElements?: UInt64;
  maxStringBytes?: UInt64;
  maxRecordDepth?: UInt64;
}
export class ConfigBuilder {
  constructor();
  apply(input: ConfigInput): this;
  finish(): RendererConfig;
  close(): void;
}
export class RendererConfig {
  private constructor();
  static defaults(): RendererConfig;
  static from(input: ConfigInput): RendererConfig;
  close(): void;
}
export type BytesInput = Buffer | ArrayBuffer | ArrayBufferView;
export class Snapshot {
  constructor(input: BytesInput);
  bytes(): Buffer;
}
export interface RenderReceipt {
  readonly operation: 1 | 2;
  readonly outputMode: 1 | 2;
  readonly inputSha256: Buffer;
  readonly outputLength: bigint;
  readonly configFingerprint: bigint;
}
export interface RenderResult { readonly bytes: Buffer; readonly receipt: RenderReceipt; }
export function renderHelp(snapshot: Snapshot | BytesInput, config: RendererConfig): RenderResult;
export function renderError(snapshot: Snapshot | BytesInput, config: RendererConfig): RenderResult;
export function ensureAbi(): void;
