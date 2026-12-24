'use strict';

const assert = require('node:assert/strict');
const test = require('node:test');
const richClick = require('..');

async function collect() {
  for (let index = 0; index < 4; index += 1) {
    global.gc();
    await new Promise((resolve) => setImmediate(resolve));
  }
}

test('builders and configs have exact native finalization under GC pressure', async () => {
  assert.equal(typeof global.gc, 'function');
  const before = richClick._testing.stats();
  let owners = Array.from({ length: 64 }, (_, index) => {
    const builder = new richClick.ConfigBuilder().apply({ width: 80 + index });
    return index % 2 === 0 ? builder : builder.finish();
  });
  const afterCreate = richClick._testing.stats();
  assert.equal(afterCreate.ownersCreated - before.ownersCreated, 96n);
  assert.equal(afterCreate.ownersDestroyed - before.ownersDestroyed, 32n);
  owners = null;
  await collect();
  const afterCollect = richClick._testing.stats();
  assert.equal(afterCollect.ownersCreated - before.ownersCreated, 96n);
  assert.equal(afterCollect.ownersDestroyed - before.ownersDestroyed, 96n);
});
