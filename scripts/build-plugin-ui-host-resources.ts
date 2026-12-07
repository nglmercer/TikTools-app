/** Builds the browser modules embedded by the desktop plugin asset host. */

import { spawnSync } from 'node:child_process';
import {
  copyFileSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { join } from 'node:path';

const root = process.cwd();
const out = join(root, '.devcache', 'plugin-ui-host-resources');
const vendor = join(root, 'crates/tiktools-desktop/vendor/plugin-ui');
const modules = [
  'broker.ts',
  'tour.ts',
  'icons.ts',
  'guides.ts',
  'kit.ts',
  'styles.ts',
  'utility.generated.ts',
  'jsx-runtime.ts',
];

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const result = spawnSync(
  process.execPath,
  [
    join(root, 'node_modules/typescript/bin/tsc'),
    '--ignoreConfig',
    ...modules.map((name) => join(root, 'packages/plugin-ui/src', name)),
    '--outDir',
    out,
    '--module',
    'es2022',
    '--target',
    'es2022',
    '--moduleResolution',
    'bundler',
    '--rewriteRelativeImportExtensions',
    '--skipLibCheck',
  ],
  { encoding: 'utf8' },
);
if (result.status !== 0) {
  process.stderr.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exit(result.status ?? 1);
}

const jsxRuntimeOutput = join(out, 'jsx-runtime.js');
const jsxRuntime = readFileSync(jsxRuntimeOutput, 'utf8');
const rewrittenJsxRuntime = jsxRuntime.replace(
  /from ['"]vue['"]/,
  "from '../vue.js'",
);
if (rewrittenJsxRuntime === jsxRuntime) {
  throw new Error('jsx-runtime host module did not retain its vue import');
}
writeFileSync(jsxRuntimeOutput, rewrittenJsxRuntime);

mkdirSync(vendor, { recursive: true });
copyFileSync(join(out, 'broker.js'), join(root, 'crates/tiktools-desktop/vendor/broker.js'));
copyFileSync(
  join(root, 'packages/plugin-ui/src/kit.css'),
  join(vendor, 'kit.css'),
);
for (const output of [
  'broker.js',
  'tour.js',
  'icons.js',
  'guides.js',
  'kit.js',
  'styles.js',
  'utility.generated.js',
  'jsx-runtime.js',
]) {
  copyFileSync(join(out, output), join(vendor, output));
}
rmSync(out, { recursive: true, force: true });
