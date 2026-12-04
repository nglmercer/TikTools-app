import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, normalize } from 'node:path';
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

function contentType(path: string): string {
  if (path.endsWith('.html')) return 'text/html; charset=utf-8';
  if (path.endsWith('.js')) return 'text/javascript; charset=utf-8';
  if (path.endsWith('.css')) return 'text/css; charset=utf-8';
  if (path.endsWith('.png')) return 'image/png';
  if (path.endsWith('.svg')) return 'image/svg+xml';
  return 'application/octet-stream';
}

async function writeInputs(): Promise<void> {
  const main = await readFile(join(templateDir, 'main.ts.tmpl'), 'utf8');
  let frame = await readFile(join(templateDir, 'index.html.tmpl'), 'utf8');
  frame = frame.replaceAll('{{name}}', 'Plugin guide testbed');
  for (const directive of ['script-src', 'style-src', 'img-src', 'font-src', 'media-src']) {
    frame = frame.replaceAll(`${directive} 'self'`, `${directive} 'self' ${origin}`);
  }
  frame = frame.replace(
    '<script type="module" src="./main.js"></script>',
    '<script type="module" src="/reporter.js"></script>\n    <script type="module" src="/src/main.ts"></script>',
  );
  await mkdir(join(workRoot, 'src'), { recursive: true });
  await mkdir(distDir, { recursive: true });
  await writeFile(join(workRoot, 'src/main.ts'), main);
  await writeFile(join(workRoot, 'frame.html'), frame);
  await writeFile(join(workRoot, 'reporter.js'), reporterSource());
}

async function buildHarness(): Promise<void> {
  await writeInputs();
  await build({
    root: workRoot,
    publicDir: false,
    logLevel: 'warn',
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

async function staticResponse(path: string): Promise<Response> {
  const requested = path === '/' || path === '/host.html' ? 'host.html' : path.slice(1).split('?')[0] ?? '';
  const filePath = normalize(join(distDir, requested));
  if (!filePath.startsWith(normalize(distDir))) return new Response('not found', { status: 404 });
  const file = Bun.file(filePath);
  if (!(await file.exists()) && requested === 'favicon.ico') return new Response(null, { status: 204 });
  return new Response(file, {
    headers: {
      'access-control-allow-origin': '*',
      'content-type': contentType(filePath),
    },
  });
}

await buildHarness();
if (buildOnly) {
  console.log(`plugin tour testbed built at ${distDir}`);
} else {
  Bun.serve({
    hostname: '127.0.0.1',
    port,
    fetch: (request) => staticResponse(new URL(request.url).pathname),
  });
  console.log(`plugin tour testbed: ${origin}/host.html`);
}
