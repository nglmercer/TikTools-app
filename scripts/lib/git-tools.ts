import { execFileSync } from 'node:child_process';

export function gitOutput(root: string, args: string[]): string {
  return execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();
}

export function sourceCommit(root: string): string {
  return gitOutput(root, ['rev-parse', 'HEAD']);
}

export function workingTreeDirty(root: string, excludePaths: readonly string[] = []): boolean {
  const exclusions = excludePaths.map((path) => `:(exclude)${path}`);
  return gitOutput(root, ['status', '--porcelain', '--', '.', ...exclusions]) !== '';
}

/** Parse owner/repo from the common HTTPS and SSH GitHub remote forms. */
export function parseGitHubRepository(url: string): string | null {
  const match = url.match(/^(?:https?:\/\/(?:[^@/?#\\\s]+@)?github\.com\/|ssh:\/\/(?:git@)?github\.com\/|git@github\.com:)([\w-]+\/[\w.-]+?)(?:\.git)?\/?$/i);
  return match?.[1] ?? null;
}
