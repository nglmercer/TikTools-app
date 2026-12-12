import { expect, test } from 'bun:test';
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { withTemporaryDirectory } from '../../../scripts/lib/fs-artifacts.ts';

const checker = resolve(import.meta.dir, '../../../scripts/build-plugin-ui-host-resources.ts');

test('the host rejects missing tour imports even when its embedded bytes match the package', async () => {
  await withTemporaryDirectory('hosted-tour-', async (root) => {
    const installed = join(root, 'node_modules/@tiktools/plugin-ui/node_modules/@remakelive/tour-engine');
    const hosted = join(root, 'crates/tiktools-core/vendor/plugin-ui');
    await mkdir(installed, { recursive: true });
    await mkdir(hosted, { recursive: true });
    await writeFile(join(root, 'node_modules/@tiktools/plugin-ui/package.json'), JSON.stringify({ exports: { './package.json': './package.json' } }));
    await writeFile(join(installed, 'package.json'), JSON.stringify({ main: './tour.js' }));

    const check = async (source: string) => {
      await writeFile(join(installed, 'tour.js'), source);
      await writeFile(join(hosted, 'tour.js'), source);
      return Bun.spawnSync([process.execPath, checker, '--check-tour'], { cwd: root });
    };

    const facade = await check("export { startTour } from './tour/start.js'");
    expect(facade.exitCode).not.toBe(0);
    expect(facade.stderr.toString()).toContain('bundle all runtime imports');
    expect((await check('export function startTour() {}')).exitCode).toBe(0);
    expect((await check('export const other = 1')).exitCode).not.toBe(0);
  });
});
