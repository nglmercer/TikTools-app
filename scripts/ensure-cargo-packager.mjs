import { spawnSync } from 'node:child_process';

const wanted = 'cargo-packager 0.11.8';
const current = spawnSync('cargo', ['packager', '--version'], { encoding: 'utf8' });
if (current.status === 0 && current.stdout.trim() === wanted) {
  console.log(`${wanted} already installed`);
} else {
  const install = spawnSync('cargo', ['install', 'cargo-packager', '--version', '0.11.8', '--locked', '--force'], { stdio: 'inherit' });
  process.exit(install.status ?? 1);
}
