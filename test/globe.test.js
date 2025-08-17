const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

test('globe assets are loaded in build output', () => {
  const indexPath = path.join(__dirname, '..', 'dist', 'index.html');
  const html = fs.readFileSync(indexPath, 'utf8');
  assert(html.includes('globe.gl.min.js'), 'globe library is not referenced');
  assert(html.includes('globe-init.js'), 'globe initialization script is not referenced');
  assert(html.includes('#globeContainer'), 'globe container id is missing');
});
