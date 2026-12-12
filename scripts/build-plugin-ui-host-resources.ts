/** Builds the browser modules embedded as plugin host resources in core. */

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
const vendor = join(root, 'crates/tiktools-core/vendor/plugin-ui');
// The hosted subpath stays stable for plugins compiled without a package bundler.
const tourBundle = Bun.resolveSync('@remakelive/tour-engine', join(root, 'packages/plugin-ui'));
const hostedTour = join(vendor, 'tour.js');
// The host serves exactly one module at the public tour URL. Byte parity
// alone would also accept a facade referencing unserved sibling modules.
const tourBytes = readFileSync(tourBundle);
const tourModule = new Bun.Transpiler({ loader: 'js' }).scan(tourBytes.toString());
if (tourModule.imports.length || !tourModule.exports.includes('startTour')) {
  throw new Error('The hosted tour must export startTour and bundle all runtime imports.');
}
if (process.argv.includes('--check-tour')) {
  if (!tourBytes.equals(readFileSync(hostedTour))) {
    throw new Error('Hosted tour engine is stale. Run bun run build:plugin-ui-host-resources.');
  }
  process.exit(0);
}

const modules = [
  'broker.ts',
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
copyFileSync(tourBundle, hostedTour);
copyFileSync(join(out, 'broker.js'), join(root, 'crates/tiktools-core/vendor/broker.js'));
copyFileSync(
  join(root, 'packages/plugin-ui/src/kit.css'),
  join(vendor, 'kit.css'),
);
for (const output of [
  'broker.js',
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
