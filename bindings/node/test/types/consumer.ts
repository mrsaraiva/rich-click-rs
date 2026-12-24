import {
  AnsiColor,
  OutputMode,
  RendererConfig,
  Snapshot,
  renderError,
  renderHelp,
} from '../..';

const snapshot = new Snapshot(Buffer.from('bytes'));
const config = RendererConfig.from({
  width: 80,
  outputMode: OutputMode.Ansi,
  ansiColor: AnsiColor.TrueColor,
  maxOutputBytes: 4096n,
});
const help = renderHelp(snapshot, config);
const error = renderError(snapshot.bytes(), config);
help.bytes.toString();
error.receipt.inputSha256.toString('hex');
config.close();
