import assert from 'node:assert/strict';
import { test } from 'node:test';
import { list, run, VERSION } from './frame-api.mjs';

const frames = [{ template: 'double_turn_tilt', width: 1800, height: 1400, mark: 'K01' }, { template: 'front_door', width: 1100, height: 2400 }];

test('lists the operations and carries the app version', () => {
  assert.ok(list().some((op) => op.name === 'thermal'));
  assert.match(VERSION, /^\d{4}\.\d+\.\d+$/);
});

test('frames from templates, with Uw per frame and an energy check', async () => {
  const made = await run('frames', { kozijnen: frames });
  assert.deepEqual(made.map((k) => k.mark), ['K01', 'D01']);
  const thermal = await run('thermal', { kozijnen: frames });
  assert.ok(thermal.every((row) => row.result.uwValue > 0));
  const energy = await run('energy', { kozijnen: frames, maxUw: 1.65 });
  assert.equal(typeof energy.compliant, 'boolean');
});

test('a saved project round-trips through "project"', async () => {
  const saved = await run('project', { kozijnen: frames });
  const again = await run('frames', { project: saved });
  assert.equal(again.length, 2);
});

test('rejects bad sizes, unknown templates and operations', async () => {
  await assert.rejects(run('frames', { kozijnen: [{ width: 10, height: 1500 }] }), { code: 'invalid_input' });
  await assert.rejects(run('frames', { kozijnen: [{ template: 'x', width: 900, height: 900 }] }), { code: 'invalid_input' });
  await assert.rejects(run('nope', {}), { code: 'unknown_operation' });
});
