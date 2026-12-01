/**
 * Detects search text that names a GitHub repository, mirroring the backend
 * `parse_query` rules (`tiktools-plugin-registry/src/github.rs`). The backend
 * re-parses authoritatively; this only decides when Explore fires the registry
 * search that resolves GitHub Releases. Mirrors must not diverge, so keep the
 * same accepted shapes: `owner/repo`, `github:owner/repo`, `github.com/owner/repo`
 * and `http(s)://github.com/owner/repo/...`.
 */
export function isGitHubQuery(value: string): boolean {
  const text = value.trim();
  if (text.length === 0 || text.length > 512 || text.split(/\s+/).length !== 1) return false;
  if (text.startsWith('github:')) return parseOwnerRepo(text.slice('github:'.length));
  if (/^https?:\/\//i.test(text)) {
    try {
      const url = new URL(text);
      if (url.hostname !== 'github.com' && url.hostname !== 'www.github.com') return false;
      return parseOwnerRepo(url.pathname.replace(/^\/+|\/+$/g, ''));
    } catch {
      return false;
    }
  }
  return parseOwnerRepo(text.startsWith('github.com/') ? text.slice('github.com/'.length) : text);
}

function parseOwnerRepo(value: string): boolean {
  const parts = value.replace(/^\/+|\/+$/g, '').split('/');
  const owner = parts[0] ?? '';
  const repo = parts[1] ?? '';
  if (owner.length === 0 || repo.length === 0) return false;
  return owner.length <= 100 && /^[a-zA-Z0-9-]+$/.test(owner) && repo.length <= 100 && /^[a-zA-Z0-9._-]+$/.test(repo);
}
