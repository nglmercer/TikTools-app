import { resolve } from 'node:path';
import { serveStaticFiles } from './lib/static-server.ts';
import { siteConfig } from './lib/site-config.ts';

const { base } = siteConfig();
const port = Number(process.env.TIKTOOLS_SITE_PORT ?? 4173);
const server = await serveStaticFiles({
  root: resolve(import.meta.dirname, '../dist/site'),
  base,
  port,
  redirectRootToBase: true,
});
console.log(`TikTools site preview: http://${server.hostname}:${server.port}${base}`);
