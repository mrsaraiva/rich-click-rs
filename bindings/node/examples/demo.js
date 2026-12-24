'use strict';

const fs = require('node:fs');
const path = require('node:path');
const richClick = require('..');

const hex = fs.readFileSync(path.join(__dirname, 'canonical_help.hex'), 'utf8').trim();
const snapshot = new richClick.Snapshot(Buffer.from(hex, 'hex'));
const config = richClick.RendererConfig.from({ width: 88, outputMode: richClick.OutputMode.Plain });
try {
  const rendered = richClick.renderHelp(snapshot, config);
  process.stdout.write(rendered.bytes);
  process.stderr.write(
    `rendered ${rendered.receipt.outputLength} bytes; fingerprint ${rendered.receipt.configFingerprint}\n`,
  );
} finally {
  config.close();
}
