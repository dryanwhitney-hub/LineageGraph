import fs from 'node:fs';
import path from 'node:path';

const root = process.cwd();
const srcDir = path.join(root, 'dist-viewer');
const dstDir = path.join(root, 'public', 'viewer-bundle');

if (!fs.existsSync(srcDir)) {
  console.error('[sync-viewer-bundle] dist-viewer not found. Run vite build -c vite.config.viewer.ts first.');
  process.exit(1);
}

fs.rmSync(dstDir, { recursive: true, force: true });
fs.mkdirSync(dstDir, { recursive: true });

const files = [];

function walk(dir, relPrefix = '') {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const srcPath = path.join(dir, entry.name);
    const relPath = relPrefix ? `${relPrefix}/${entry.name}` : entry.name;
    const dstPath = path.join(dstDir, relPath);
    if (entry.isDirectory()) {
      fs.mkdirSync(dstPath, { recursive: true });
      walk(srcPath, relPath);
    } else {
      fs.copyFileSync(srcPath, dstPath);
      files.push(relPath);
    }
  }
}

walk(srcDir);
fs.writeFileSync(
  path.join(dstDir, 'bundle-manifest.json'),
  JSON.stringify({ files }, null, 2) + '\n',
  'utf-8'
);

console.log(`[sync-viewer-bundle] Synced ${files.length} viewer assets to public/viewer-bundle`);
