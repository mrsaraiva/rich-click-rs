'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const { Worker } = require('node:worker_threads');

test('Worker environments render with isolated owners concurrently', async () => {
  const packagePath = path.resolve(__dirname, '..');
  const snapshot = fs.readFileSync(path.join(__dirname, '../examples/canonical_help.hex'), 'utf8').trim();
  const source = `
    const { parentPort, workerData } = require('node:worker_threads');
    const richClick = require(workerData.packagePath);
    const config = richClick.RendererConfig.from({ width: workerData.width });
    const result = richClick.renderHelp(Buffer.from(workerData.snapshot, 'hex'), config);
    parentPort.postMessage({ length: result.bytes.length, receipt: result.receipt.outputLength.toString() });
    config.close();
  `;
  const run = (width) => new Promise((resolve, reject) => {
    const worker = new Worker(source, {
      eval: true,
      workerData: { packagePath, snapshot, width },
      env: { ...process.env, RICH_CLICK_RS_NATIVE_TEST: '1' },
    });
    worker.once('message', resolve);
    worker.once('error', reject);
    worker.once('exit', (code) => { if (code !== 0) reject(new Error(`Worker exited with ${code}`)); });
  });
  const results = await Promise.all([72, 80, 88, 96].map(run));
  assert.equal(results.length, 4);
  assert.ok(results.every(({ length, receipt }) => BigInt(length) === BigInt(receipt) && length > 0));
});
