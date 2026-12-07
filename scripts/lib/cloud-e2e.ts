import { randomBytes } from 'node:crypto';

export type E2eCredentials = { email: string; password: string };
export type CliResult = { code: number; out: string; err: string };

export function temporaryCredentials(): E2eCredentials {
  return {
    email: `e2e-${Date.now()}-${randomBytes(3).toString('hex')}@example.test`,
    password: `E2e-${randomBytes(12).toString('hex')}!`,
  };
}

export async function signUpAccount(origin: string, credentials: E2eCredentials): Promise<void> {
  const response = await fetch(`${origin}/api/auth/sign-up/email`, {
    method: 'POST',
    headers: { Origin: origin, 'Content-Type': 'application/json' },
    body: JSON.stringify({ name: 'E2E test', ...credentials }),
  });
  if (response.status !== 200) {
    throw new Error(`sign-up failed with HTTP ${response.status}; is the backend running at ${origin}?`);
  }
}

export async function signInAccount(origin: string, credentials: E2eCredentials): Promise<string> {
  const response = await fetch(`${origin}/api/auth/sign-in/email`, {
    method: 'POST',
    headers: { Origin: origin, 'Content-Type': 'application/json' },
    body: JSON.stringify(credentials),
  });
  if (response.status !== 200) throw new Error(`sign-in failed with HTTP ${response.status}`);
  return response.headers.getSetCookie().map((cookie) => cookie.split(';')[0]).join('; ');
}

/** Drive the browserless cloud handoff while the caller owns its CLI transport. */
export async function completeCloudHandoff(options: {
  origin: string;
  cookie: string;
  browserUrl: string;
  completeLogin: () => Promise<CliResult>;
  waitMs?: number;
}): Promise<void> {
  const url = new URL(options.browserUrl);
  const handoff = await fetch(`${options.origin}/api/v1/desktop/handoff`, {
    method: 'POST',
    headers: { Origin: options.origin, 'Content-Type': 'application/json', Cookie: options.cookie },
    body: JSON.stringify({
      redirectUri: url.searchParams.get('redirectUri'),
      codeChallenge: url.searchParams.get('codeChallenge'),
      state: url.searchParams.get('state'),
    }),
  });
  if (handoff.status !== 200) throw new Error(`handoff failed with HTTP ${handoff.status}`);
  const { callbackUrl } = (await handoff.json()) as { callbackUrl: string };
  const completing = options.completeLogin();
  await Bun.sleep(options.waitMs ?? 500);
  const delivered = await fetch(callbackUrl);
  if (!delivered.ok) throw new Error(`callback delivery failed with HTTP ${delivered.status}`);
  const completed = await completing;
  if (completed.code !== 0) throw new Error(`login completion failed: ${completed.err || completed.out}`);
}
