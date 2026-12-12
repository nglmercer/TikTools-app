import { describe, expect, test } from 'bun:test';
import { join } from 'node:path';
import { parseCliArgs, integerOption, requiredOption } from '../../../../scripts/lib/cli-args.ts';
import { sha256Bytes, walkFiles, withTemporaryDirectory, writeIfChanged } from '../../../../scripts/lib/fs-artifacts.ts';
import { parseGitHubRepository } from '../../../../scripts/lib/git-tools.ts';

describe('shared script tooling', () => {
  test('parses strict values, inline values, and flags', () => {
    const parsed = parseCliArgs(['--output', 'dist', '--publish', '--port=4173'], {
      values: ['--output', '--port'],
      flags: ['--publish'],
    });
    expect(requiredOption(parsed, '--output')).toBe('dist');
    expect(integerOption(parsed, '--port', 0, { min: 1, max: 65535 })).toBe(4173);
    expect(parsed.flags.has('--publish')).toBe(true);
  });

  test('keeps equals signs in inline and separate values, including an empty inline value', () => {
    const parse = (args: string[]) => parseCliArgs(args, { values: ['--out'], flags: ['--check'] });
    const path = '/tmp/profile=a=b';
    expect(parse([`--out=${path}`]).values.get('--out')).toBe(path);
    expect(parse(['--out', path]).values.get('--out')).toBe(path);
    expect(parse(['--out=']).values.get('--out')).toBe('');
    expect(() => parse(['--check='])).toThrow('does not take a value');
    expect(() => parse(['--check=a=b'])).toThrow('does not take a value');
  });

  test('rejects unknown, duplicate, and missing options', () => {
    const parse = (args: string[]) => parseCliArgs(args, { values: ['--out'], flags: ['--check'] });
    expect(() => parse(['--wat'])).toThrow('unknown option');
    expect(() => parse(['--out', 'a', '--out', 'b'])).toThrow('duplicate');
    expect(() => parse(['--out'])).toThrow('requires a value');
  });

  test('walks files and uses scoped temporary directories', async () => {
    await withTemporaryDirectory('tiktools-tools-test-', async (directory) => {
      const file = join(directory, 'one.txt');
      expect(await writeIfChanged(file, 'one')).toBe(true);
      expect(await writeIfChanged(file, 'one')).toBe(false);
      expect((await walkFiles(directory)).map((path) => path.endsWith('one.txt'))).toEqual([true]);
    });
  });

  test('hashes bytes and parses GitHub remotes', () => {
    expect(sha256Bytes('abc')).toBe('ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad');
    expect(parseGitHubRepository('https://github.com/owner/repo.git')).toBe('owner/repo');
    expect(parseGitHubRepository('git@github.com:owner/repo.git')).toBe('owner/repo');
  });
});
