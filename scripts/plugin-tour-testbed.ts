import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { serveStaticFiles } from './lib/static-server.ts';
import vue from '@vitejs/plugin-vue';
import { build } from 'vite';

const root = join(import.meta.dir, '..');
const templateDir = join(root, 'crates/tiktools-plugin-devkit/templates/webview-ui');
const outputRoot = join(root, 'dist/plugin-tour-testbed');
const workRoot = join(outputRoot, 'work');
const distDir = join(outputRoot, 'public');
const args = process.argv.slice(2);
const buildOnly = args.includes('--build');
const portArg = args.find((arg) => arg.startsWith('--port='));
const port = Number(portArg?.slice('--port='.length) ?? 4174);
if (!Number.isInteger(port) || port <= 0) throw new Error(`invalid --port value: ${portArg ?? '(missing)'}`);

const origin = `http://127.0.0.1:${port}`;

function reporterSource(): string {
  return `const send = (kind, value) => parent.postMessage({ harness: kind, value }, '*');
window.addEventListener('error', (event) => send('error', event.message));
window.addEventListener('unhandledrejection', (event) => send('unhandledrejection', String(event.reason)));
for (const level of ['error', 'warn']) {
  const original = console[level];
  console[level] = (...args) => {
    send('console-' + level, args.map(String).join(' '));
    original.apply(console, args);
  };
}
`;
}

function hostSource(): string {
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>TikTools plugin tour testbed</title>
  <style>
    body { margin: 0; min-height: 100vh; box-sizing: border-box; padding: 20px; color: #eee; background: #080810; font-family: system-ui, sans-serif; }
    h1 { margin: 0 0 10px; font-size: 20px; }
    iframe { width: 100%; height: 720px; border: 2px solid #444; border-radius: 12px; background: #101018; }
    #log { min-height: 48px; margin-top: 12px; padding: 12px; white-space: pre-wrap; border-radius: 8px; background: #15151f; font: 13px/1.4 ui-monospace, monospace; }
  </style>
</head>
<body>
  <h1>Sandboxed plugin tour testbed</h1>
  <iframe id="frame" src="/frame.html" sandbox="allow-scripts"></iframe>
  <div id="log">broker log: waiting</div>
  <script>
    const frame = document.getElementById('frame');
    const log = document.getElementById('log');
    const lines = [];
    const add = (line) => {
      lines.push(line);
      log.textContent = lines.slice(-8).join('\\n');
    };
    window.addEventListener('message', (event) => {
      const data = event.data;
      if (!data || typeof data !== 'object') return;
      if (typeof data.harness === 'string') {
        add(data.harness + ': ' + data.value);
        return;
      }
      if (data.apiVersion !== 1 || typeof data.id !== 'string') return;
      add('broker request ' + data.method);
      const result = data.method === 'settings.get'
        ? { serverUrl: 'https://sandboxed-broker.test' }
        : null;
      frame.contentWindow.postMessage({ apiVersion: 1, id: data.id, ok: true, result }, '*');
    });
  </script>
</body>
</html>
`;
}

async function writeInputs(): Promise<void> {
  let frame = await readFile(join(templateDir, 'index.html.tmpl'), 'utf8');
  frame = frame.replaceAll('{{name}}', 'Plugin guide testbed');
  for (const directive of ['script-src', 'style-src', 'img-src', 'font-src', 'media-src']) {
    frame = frame.replaceAll(`${directive} 'self'`, `${directive} 'self' ${origin}`);
  }
  frame = frame.replace(
    '<script type="module" src="./main.js"></script>',
    '<script type="module" src="/reporter.js"></script>\n    <script type="module" src="/src/main.ts"></script>',
  );
  await mkdir(join(workRoot, 'src/helpers'), { recursive: true });
  await mkdir(distDir, { recursive: true });
  await writeFile(join(workRoot, 'src/main.ts'), "import { createApp } from 'vue';\nimport App from './App.vue';\ncreateApp(App).mount(document.getElementById('app'));\n");
  const component = (await readFile(join(templateDir, 'App.vue.tmpl'), 'utf8')).replaceAll('{{name}}', 'Plugin guide testbed');
  await writeFile(join(workRoot, 'src/App.vue'), component);
  await writeFile(join(workRoot, 'src/helpers/settings.ts'), await readFile(join(templateDir, 'settings.ts.tmpl'), 'utf8'));
  await writeFile(join(workRoot, 'frame.html'), frame);
  await writeFile(join(workRoot, 'reporter.js'), reporterSource());
}

async function buildHarness(): Promise<void> {
  await writeInputs();
  await build({
    root: workRoot,
    publicDir: false,
    logLevel: 'warn',
    plugins: [vue()],
    resolve: {
      alias: [
        { find: '@tiktools/plugin-ui/guides', replacement: join(root, 'packages/plugin-ui/src/guides.ts') },
        { find: '@tiktools/plugin-ui/tour', replacement: join(root, 'packages/plugin-ui/src/tour.ts') },
        { find: '@tiktools/plugin-ui/kit.css', replacement: join(root, 'packages/plugin-ui/src/kit.css') },
        { find: '@tiktools/plugin-ui/kit', replacement: join(root, 'packages/plugin-ui/src/kit.ts') },
        { find: '@tiktools/plugin-ui', replacement: join(root, 'packages/plugin-ui/src/broker.ts') },
      ],
    },
    build: {
      outDir: distDir,
      emptyOutDir: true,
      rollupOptions: { input: join(workRoot, 'frame.html') },
    },
  });
  await writeFile(join(distDir, 'host.html'), hostSource());
  await writeFile(join(distDir, 'reporter.js'), reporterSource());
}

await buildHarness();
if (buildOnly) {
  console.log(`plugin tour testbed built at ${distDir}`);
} else {
  await serveStaticFiles({
    root: distDir,
    port,
    rootIndex: 'host.html',
    headers: { 'access-control-allow-origin': '*' },
  });
  console.log(`plugin tour testbed: ${origin}/host.html`);
}
