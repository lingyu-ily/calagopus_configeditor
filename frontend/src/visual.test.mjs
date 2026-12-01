import assert from 'node:assert/strict';
import test from 'node:test';
import { applyVisualEdit, parseVisual } from './visual.ts';

test('properties edit preserves comments, spacing, and CRLF', () => {
  const original = '# server note\r\nmax-players = 20  \r\nonline-mode=true\r\n';
  const parsed = parseVisual(original, 'properties');
  assert.equal(parsed.editable, true);
  const next = applyVisualEdit(original, 'properties', parsed.fields[0], '30');
  assert.equal(next, '# server note\r\nmax-players = 30  \r\nonline-mode=true\r\n');
});

test('INI section and comment are preserved', () => {
  const original = '; note\n[ServerSettings]\nName=Old\n';
  const field = parseVisual(original, 'ini').fields[0];
  assert.equal(field.label, 'ServerSettings › Name');
  assert.equal(applyVisualEdit(original, 'ini', field, 'New'), '; note\n[ServerSettings]\nName=New\n');
});

test('duplicate keys, inline comments, and unsupported commands are raw only', () => {
  assert.equal(parseVisual('a=1\na=2\n', 'properties').editable, false);
  assert.equal(parseVisual('a=1 # note\n', 'properties').editable, false);
  assert.equal(parseVisual('sets sv_projectName "Test"\n', 'cfg').editable, false);
});

test('canonical JSON edits nested value and preserves line ending', () => {
  const original = '{\r\n  "server": {\r\n    "enabled": true\r\n  }\r\n}\r\n';
  const parsed = parseVisual(original, 'json');
  assert.equal(parsed.editable, true);
  assert.equal(applyVisualEdit(original, 'json', parsed.fields[0], false), original.replace('true', 'false'));
});

test('noncanonical JSON and YAML require raw mode', () => {
  assert.equal(parseVisual('{ "a": 1 }', 'json').editable, false);
  assert.equal(parseVisual('a: 1\n# note\n', 'yaml').editable, false);
});

test('visual values cannot introduce another line', () => {
  const original = 'NAME=value\n';
  const field = parseVisual(original, 'env').fields[0];
  assert.equal(applyVisualEdit(original, 'env', field, 'x\nOTHER=bad'), null);
  assert.equal(applyVisualEdit(original, 'env', field, 'has spaces'), null);
});
