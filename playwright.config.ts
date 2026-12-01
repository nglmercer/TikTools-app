import { defineConfig, devices } from '@playwright/test';

const webPort = Number(process.env.TIKTOOLS_WEB_PORT ?? 3000);
const baseURL = `http://127.0.0.1:${webPort}`;

/**
 * Browser-level E2E for the Vite/Vue SPA in Chromium.
 *
 * Playwright never drives the Wry shell: native behavior stays covered by
 * Rust tests, while these specs exercise the frontend against a fake host
 * installed at the exact `window.ipc` boundary
 * (`tests/e2e/fixtures/tiktools-host.ts`).
 *
 * Docs: `docs/content/en/developer/testing.md`.
 */
export default defineConfig({
  testDir: './tests/e2e',

  // One Chromium project owns the canonical screenshot baselines. The dev
  // server is shared (`reuseExistingServer`), so specs run serially.
  fullyParallel: false,
  workers: 1,

  use: {
    baseURL,
    viewport: { width: 1440, height: 900 },
    deviceScaleFactor: 1,
    colorScheme: 'dark',
    // Screens, tabs and popups animate by default; most specs assert end states, so motion is opt-in per spec.
    reducedMotion: 'reduce',
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
  },

  projects: [
    {
      name: 'chromium',
      use: {
        ...devices['Desktop Chrome'],
        viewport: { width: 1440, height: 900 },
        launchOptions: {
          // Headless Chromium otherwise takes LCD/hinting decisions from the
          // host fontconfig setup. Pin them so the self-hosted e2e fonts rasterize
          // the same way on a developer machine and on the Ubuntu runner.
          args: ['--disable-lcd-text', '--font-render-hinting=none'],
        },
      },
    },
  ],

  webServer: {
    command: 'bun scripts/task.ts serve',
    url: baseURL,
    reuseExistingServer: true,
    timeout: 120_000,
  },

  expect: {
    toHaveScreenshot: {
      animations: 'disabled',
      caret: 'hide',
    },
  },
});
