import { createHash } from 'node:crypto';
import { cp, mkdir, mkdtemp, readdir, readFile, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';

export async function pathExists(path: string): Promise<boolean> {
  return stat(path).then(() => true, () => false);
}

export async function isFile(path: string): Promise<boolean> {
  return stat(path).then((info) => info.isFile(), () => false);
}

export async function walkFiles(directory: string): Promise<string[]> {
  const entries = await readdir(directory, { withFileTypes: true });
  const nested = await Promise.all(entries.map((entry) => {
    const path = join(directory, entry.name);
    return entry.isDirectory() ? walkFiles(path) : Promise.resolve([path]);
  }));
  return nested.flat();
}

export function sha256Bytes(bytes: Uint8Array | string): string {
  return createHash('sha256').update(bytes).digest('hex');
}

export async function sha256File(path: string): Promise<string> {
  return sha256Bytes(await readFile(path));
}

export async function withTemporaryDirectory<T>(prefix: string, run: (directory: string) => Promise<T>): Promise<T> {
  const directory = await mkdtemp(join(tmpdir(), prefix));
  try {
    return await run(directory);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

/** Replace a target directory without ever allowing the source tree to be deleted. */
export async function replaceDirectory(source: string, target: string): Promise<void> {
  const sourceWithinTarget = relative(target, source);
  if (sourceWithinTarget === '' || (!sourceWithinTarget.startsWith('..') && !isAbsolute(sourceWithinTarget))) {
    throw new Error(`refusing to replace ${target}: it contains the source ${source}`);
  }
  await rm(target, { recursive: true, force: true });
  await mkdir(dirname(target), { recursive: true });
  await cp(source, target, { recursive: true });
}

/** Write only when content changed; returns whether the file was replaced. */
export async function writeIfChanged(path: string, content: string | Uint8Array): Promise<boolean> {
  const next = typeof content === 'string' ? content : Buffer.from(content).toString('binary');
  try {
    const current = await readFile(path);
    const currentText = Buffer.from(current).toString('binary');
    if (currentText === next) return false;
  } catch {
    // Missing or unreadable files are replaced below.
  }
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, content);
  return true;
}

export function assertInside(root: string, candidate: string): string {
  const actualRoot = resolve(root);
  const actual = resolve(candidate);
  if (actual !== actualRoot && !actual.startsWith(actualRoot + sep)) {
    throw new Error(`path escapes artifact root: ${candidate}`);
  }
  return actual;
}
