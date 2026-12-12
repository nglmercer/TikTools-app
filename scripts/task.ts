import { cp, rm, stat } from 'node:fs/promises';
import { join } from 'node:path';
import { assertWidgetBundle, GATEWAY_WIDGET_KINDS } from './lib/gateway-widgets.ts';
import { ProcessCancelled, createProcessRunner, exitCodeForSignal, forwardTerminationSignals } from './lib/process-runner.ts';
import { fastSuiteCommands, runTargetedTests, verifyRustFilter } from './lib/test-runner.ts';
import { runSiteTask } from './lib/site-tasks.ts';
import { getTask, listTasks, registerPluginTasks } from './lib/task-registry.ts';

const root = join(import.meta.dir, '..');
const bun = process.execPath;
const isWindows = process.platform === 'win32';

const NAMED_BATCHED_TEST =
  'e2e_batched_likes_trigger_saved_150_goals_without_breaking_old_templates';

const USAGE =
  'Usage: bun scripts/task.ts <start|dev|build|lint|ci|test> [options]\n' +
  'Public scripts (package.json): start (desktop dev), dev (headless dev), build, lint, ci, test.\n' +
  'Targeted tests: `test` (fast units), `test rust <crate> [filter] [--features <list>]`,\n' +
  '`test web [filter] [--watch|--changed]`, `test bun <area> [filter]`,\n' +
  '`test plugin <name> [filter]`, `test e2e [filter]`, `test --changed`.\n' +
  'Internal steps used by CI and guides: frontend-lint, frontend-typecheck:vize, frontend-test, frontend-build,\n' +
  'rust-lint, rust <cargo args>, rust-test-sharded, widgets, utility-css, utility-css:check, plugins <args>, plugin-tour-testbed [--build] [--port=N], tasks, plugin:<id>:<command>, e2e [args], package, cli [args],\n' +
  'version [check|bump <v>], release [cut <v>|watch [run-id]], contracts [args], serve [args], packaged, prepare-plugins, sync-web [target-web-directory].\n' +
  'Site tasks: docs dev|check|build|test|preview, demo dev|build, site dev|build|preview.';

// Every spawned child is tracked by the shared runner so SIGINT/SIGTERM stop
// the whole launcher tree (Vite, the desktop host, cargo) instead of orphaning
// it, and no further command starts once cancelled. Only this entry point
// registers the signal handlers; imported helpers never do.
const runner = createProcessRunner({ cwd: root });
forwardTerminationSignals(runner);

const run = (...cmd: string[]): Promise<void> => runner.run(cmd);

const script = (name: string, ...args: string[]) => run(bun, `scripts/${name}`, ...args);
// On Android `bun x --no-install <tool>` does not launch the binary (bun
// cannot resolve .bin shims there). Call the tool's JS entry point with the
// host Node runtime instead, which works on Termux.
const tool = (name: string, ...args: string[]) => {
  if (process.platform === 'android') {
    return run(process.execPath, join(root, 'node_modules', name, 'bin', `${name}.js`), ...args);
  }
  return run(bun, 'x', '--no-install', name, ...args);
};
const cargo = (...args: string[]) => run(bun, 'scripts/cargo-with-linker.mjs', ...args);

function needNoArgs(command: string, args: string[]): void {
  if (args.length > 0) {
    throw new Error(
      `\`bun scripts/task.ts ${command}\` takes no arguments (got: ${args.join(' ')}).\n${USAGE}`,
    );
  }
}

async function assertFile(relative: string, hint: string): Promise<void> {
  const exists = await stat(join(root, relative)).then(
    (info) => info.isFile(),
    () => false,
  );
  if (!exists) throw new Error(`expected artifact missing: ${relative} — ${hint}`);
}

async function utilityCss(check = false): Promise<void> {
  await script('generate-utility-css.ts', ...(check ? ['--check'] : []));
}

async function widgets(): Promise<void> {
  await utilityCss();
  // One schema-driven runtime bundle serves every widget path: the unified
  // overlay bundle builds once and fans out into each `/widgets/<kind>/`
  // directory, where the runtime derives the kind and behavior from the URL.
  await tool('vite', 'build', '--config', 'src/widgets/overlay/vite.config.ts');
  const built = join(root, 'dist', 'widgets', 'overlay');
  if (!(await stat(join(built, 'index.html')).then((info) => info.isFile(), () => false)))
    throw new Error('overlay runtime bundle missing: dist/widgets/overlay/index.html');
  for (const kind of GATEWAY_WIDGET_KINDS) {
    const target = join(root, 'dist', 'widgets', kind);
    await rm(target, { recursive: true, force: true });
    await cp(built, target, { recursive: true });
  }
  // Fail loudly when a widget bundle is absent instead of letting the
  // gateway or the widget suites serve a 404.
  await assertWidgetBundle(join(root, 'dist', 'widgets'));
}

async function frontendLint(): Promise<void> {
  // oxlint-vize covers core/typescript/vue-template rules at native speed;
  // scripts/lint-custom.ts carries the two project-specific enforcements
  // oxlint cannot express. Both must stay zero-diagnostic, same as the
  // retired eslint pipeline did.
  // `src` runs in its own invocation: the vize bridge mishandles HTML-bearing
  // trees combined with other targets (upstream-reported). Standalone HTML was
  // never linted by the retired eslint pipeline either.
  // `src` also uses the overrides-free config: with any `overrides` block the
  // bridge exits 1 with "ConfigOverrides: configuration overrides are
  // unqualified" after reporting zero diagnostics (upstream
  // https://github.com/ubugeeei-prod/vize/issues/14747, tracked locally in
  // https://github.com/RemakeLive/TikTools-app/issues/159). The other targets
  // keep the full config, so the test overrides still apply there.
  await tool('oxlint-vize', '-c', '.oxlintrc.src.json', '--deny-warnings', 'src');
  await tool('oxlint-vize', '-c', '.oxlintrc.json', '--deny-warnings', 'scripts', 'tests/unit', 'tests/e2e', 'tests/site', 'tests/shared', 'tests/bun', 'packages', 'vite.config.ts', 'vitest.config.ts', 'vitest.widgets.config.ts');
  // The src config above must stay overrides-free (see the bridge note
  // upstream), so the fixture rules for src/**/testing/** are enforced by
  // scanning those directories with the full config, whose overrides apply.
  await tool('oxlint-vize', '-c', '.oxlintrc.json', '--deny-warnings', 'src/automation/behavior/testing', 'src/web/entities/automation/testing', 'src/web/entities/live-event/model/testing', 'src/web/entities/rule-template/testing', 'src/web/features/sync-changes/testing', 'src/web/shared/lib/testing', 'src/web/shared/testing');
  await script('lint-custom.ts');
  // The gate typecheck is the native TypeScript 7.1 beta through Vize's
  // content mapper: measured zero divergences against vue-tsc on this
  // codebase at ~7x the speed. vue-tsc stays available as
  // `frontend-typecheck:full` for periodic validation; any divergence is an
  // upstream report, never a local silence (see AGENTS.md).
  await frontendTypecheckVize();
  await run(process.execPath, join(root, 'node_modules', 'typescript-vize', 'bin', 'tsc'), '--noEmit', '-p', 'packages/plugin-sdk/tsconfig.json');
  await run(process.execPath, join(root, 'node_modules', 'typescript-vize', 'bin', 'tsc'), '--noEmit', '-p', 'packages/plugin-ui/tsconfig.json');
}


// Experimental native typecheck through Vize's content mapper on TypeScript
// 7.1 beta. Parallel to the authoritative `vue-tsc` gate on purpose: divergences
// are upstream reports, not local failures. See AGENTS.md for the reporting policy.
async function frontendTypecheckVize(): Promise<void> {
  const binary = join(root, 'node_modules', 'typescript-vize', 'bin', 'tsc');
  if (!(await Bun.file(binary).exists()))
    throw new Error('typescript-vize is not installed; run `bun install` first');
  await run(process.execPath, binary, '--runExternalCode', '--noEmit', '-p', 'tsconfig.vize.json');
}

async function rustLint(): Promise<void> {
  await cargo('fmt', '--all', '--', '--check');
  await cargo('clippy', '--workspace', '--all-targets', '--all-features', '--locked', '--', '-D', 'warnings');
}

async function tests(): Promise<void> {
  // The same three suites as `bun run test`: Bun units, web Vitest and
  // widgets Vitest, one invocation each so an unmatched pattern fails loudly
  // instead of hiding behind a sibling suite that still matches.
  // Plugin packages live in the external plugins-example-tiktools
  // repository and run their own suites there.
  // Browser specs (tests/e2e, widget/gateway .e2e.ts) need
  // built assets and Playwright browsers; run them explicitly with
  // `bun scripts/task.ts e2e ...` after `bun run build`.
  for (const cmd of fastSuiteCommands({ bun })) await run(...cmd);
}

/** Fail when a required Rust regression test no longer exists: a bare
 * filtered `cargo test <name>` would otherwise pass with 0 tests run. */
async function verifyRustTestExists(pkg: string, features: string, name: string): Promise<void> {
  console.log(`\n> cargo test -p ${pkg} --features ${features} -- --list (verifying ${name})`);
  await verifyRustFilter(runner, { crate: pkg, features, filter: name, lib: true });
  console.log(`Found required Rust test: ${name}`);
}

/** Sandbox control API verification (mirrors the CI rust job): builds the
 * CLI and runs `api verify --sandbox` against an isolated runtime. */
async function controlApiVerify(): Promise<void> {
  await cargo('build', '-p', 'tiktools-cli', '--locked');
  // The debug CLI is what developers and CI verify against; the release
  // desktop binary is asserted separately in build().
  const cli = isWindows ? 'target/debug/tiktools.exe' : 'target/debug/tiktools';
  await assertFile(cli, 'rebuild the CLI first');
  await run(join(root, cli), 'api', 'verify', '--sandbox');
}

/**
 * The adapter's pairing page is a committed static build embedded with
 * `include_str!`; `src/pairing` is its only source.
 */
async function pairingPage(): Promise<void> {
  await tool('vite', 'build', '--config', 'src/pairing/vite.config.ts');
}

async function build(): Promise<void> {
  // Widget bundles are TikTools-owned OBS widgets (served by the external
  // Event Gateway plugin); build them explicitly first.
  await widgets();
  await pairingPage();
  await tool('vite', 'build');
  await assertFile('dist/web/index.html', 'run `bun run build` again');
  // Plugins are not part of the application build: they live in the
  // external plugins-example-tiktools repository and install separately.
  await cargo('build', '-p', 'tiktools-desktop', '--release', '--locked');
  const desktopBinary = isWindows ? 'target/release/tiktools-desktop.exe' : 'target/release/tiktools-desktop';
  await assertFile(desktopBinary, 'rebuild the desktop release binary first');
  // The release host reads <executable directory>/web, never dist/web. Copy a
  // complete, fresh bundle next to the binary so running it directly cannot
  // mix a new JS chunk with CSS left over from an older build.
  await script('sync-web-assets.ts');
  if (isWindows) {
    await run(bun, 'scripts/check-windows-pe.ts', 'target/release/tiktools-desktop.exe');
  }
}

async function ci(): Promise<void> {
  // Rebuild the embedded pairing page and fail if the committed output drifted.
  await pairingPage();
  await run('git', 'diff', '--exit-code', '--', 'crates/tiktools-cli/src/web/generated');
  await utilityCss(true);
  await script('generate-contracts.ts', '--check');
  await script('check-tiktok-signer-revision.ts');
  await frontendLint();
  await rustLint();
  await tests();
  await cargo('test', '--workspace', '--locked', '--', '--test-threads=1');
  await verifyRustTestExists('tiktools-core', 'native-tiktok', NAMED_BATCHED_TEST);
  await cargo('test', '-p', 'tiktools-core', '--locked', '--features', 'native-tiktok', '--lib', NAMED_BATCHED_TEST);
  await cargo('test', '-p', 'tiktools-cli', '--features', 'local-web', '--locked');
  await controlApiVerify();
  // MSRV and the Windows GUI-subsystem checks stay platform/toolchain
  // specific: they run in the dedicated CI jobs, not in the local gate.
  await build();
}

async function versionCommand(args: string[]): Promise<void> {
  if (args.length === 0 || args[0] === 'check') {
    if (args.length > 1) throw new Error(`\`version check\` takes no arguments.\n${USAGE}`);
    await script('check-version.ts');
  } else if (args[0] === 'bump') {
    await script('bump-version.ts', ...args.slice(1));
  } else {
    throw new Error(`unknown version subcommand: ${args[0]} (expected check or bump).\n${USAGE}`);
  }
}

const [command, ...args] = process.argv.slice(2);
try {
  switch (command) {
    case 'docs':
    case 'demo':
    case 'site':
      await runSiteTask(command, args, { run, script, tool, bun });
      break;
    case 'start':
      needNoArgs('start', args);
      await script('start-dev.ts');
      break;
    case 'dev':
      needNoArgs('dev', args);
      await script('start-web-dev.ts');
      break;
    case 'build':
      needNoArgs('build', args);
      await build();
      break;
    case 'lint':
      needNoArgs('lint', args);
      await frontendLint();
      await rustLint();
      // Fixtures are byte-exact copies of the example-plugins checkout; a
      // no-op success when the sibling repository is not present.
      await script('sync-plugin-fixtures.ts', '--check');
      break;
    case 'ci':
      needNoArgs('ci', args);
      await ci();
      break;
    case 'test':
      await runTargetedTests(args, { root, runner });
      break;
    case 'utility-css':
      needNoArgs('utility-css', args);
      await utilityCss();
      break;
    case 'utility-css:check':
      needNoArgs('utility-css:check', args);
      await utilityCss(true);
      break;
    case 'frontend-lint':
      needNoArgs('frontend-lint', args);
      await frontendLint();
      break;
    case 'frontend-test':
      needNoArgs('frontend-test', args);
      await tests();
      break;
    case 'frontend-build':
      await tool('vite', 'build', ...args);
      break;
    case 'frontend-typecheck:vize':
      needNoArgs('frontend-typecheck:vize', args);
      await frontendTypecheckVize();
      break;
    case 'frontend-typecheck:full':
      needNoArgs('frontend-typecheck:full', args);
      await tool('vue-tsc', '--noEmit');
      await tool('vue-tsc', '--noEmit', '-p', 'packages/plugin-sdk/tsconfig.json');
      await tool('vue-tsc', '--noEmit', '-p', 'packages/plugin-ui/tsconfig.json');
      break;
    case 'rust-lint':
      needNoArgs('rust-lint', args);
      await rustLint();
      break;
    case 'rust':
      if (!args.length) throw new Error(`\`bun scripts/task.ts rust\` needs cargo arguments.\n${USAGE}`);
      await cargo(...args);
      break;
    case 'cli': {
      // Transparent passthrough to the debug control CLI (`bun run tiktools ...`).
      // Builds it only when missing: a cargo freshness check costs minutes on
      // this workspace even when nothing changed, so after editing Rust crates
      // rebuild explicitly with `bun scripts/task.ts rust build -p tiktools-cli`.
      const cliBinary = join(root, isWindows ? 'target/debug/tiktools.exe' : 'target/debug/tiktools');
      const built = await stat(cliBinary).then(
        (info) => info.isFile(),
        () => false,
      );
      if (!built) {
        console.error('target/debug/tiktools is missing; building it once now.');
        await cargo('build', '-p', 'tiktools-cli', '--locked');
      }
      // Exit codes are propagated exactly (host_unavailable is 3, ...), which
      // the shared runner cannot express; CLI calls are short-lived, so child
      // tracking adds nothing here.
      const cliArgs = args[0] === '--' ? args.slice(1) : args;
      const child = Bun.spawn([cliBinary, ...cliArgs], {
        cwd: root,
        stdin: 'inherit',
        stdout: 'inherit',
        stderr: 'inherit',
      });
      process.exitCode = (await child.exited) ?? 1;
      break;
    }
    case 'rust-test-sharded':
      needNoArgs('rust-test-sharded', args);
      await script('rust-test-sharded.ts');
      break;
    case 'widgets':
      needNoArgs('widgets', args);
      await widgets();
      break;
    case 'plugins':
      await script('build-plugin.ts', ...args);
      break;
    case 'plugin-tour-testbed':
      await script('plugin-tour-testbed.ts', ...args);
      break;
    case 'remote-plugin':
      // Deprecated: remote control is an installable plugin now. Its commands
      // come from the manifest via `plugin:<id>:<command>` tasks below.
      console.error('`remote-plugin` is deprecated; use `bun scripts/task.ts plugin:remote-control:test` or `plugins --plugin remote-control`.');
      process.exitCode = 2;
      break;
    case 'e2e':
      await tool('playwright', ...args.length ? args : ['test']);
      break;
    case 'package':
      needNoArgs('package', args);
      await script('package-release.ts');
      break;
    case 'version':
      await versionCommand(args);
      break;
    case 'release':
      if (args[0] === 'watch') {
        await script('release-watch.ts', ...args.slice(1));
      } else if (args[0] === 'cut') {
        await script('release-cut.ts', ...args.slice(1));
      } else {
        throw new Error(`unknown release subcommand: ${args[0] ?? '(none)'} (expected cut or watch).\n${USAGE}`);
      }
      break;
    case 'contracts':
      await script('generate-contracts.ts', ...args);
      break;
    case 'serve':
      await tool('vite', '--host', '127.0.0.1', ...args);
      break;
    case 'packaged':
      needNoArgs('packaged', args);
      await script('start-packaged.ts');
      break;
    case 'prepare-plugins':
      needNoArgs('prepare-plugins', args);
      await (await import('./dev-plugins.ts')).prepareDevelopmentPlugins();
      break;
    case 'sync-web':
      if (args.length > 1) throw new Error('`sync-web` takes at most one target directory');
      await script('sync-web-assets.ts', ...args);
      break;
    default: {
      // Plugin-contributed tasks are registered from installed manifests and
      // never require editing this file (e.g. `plugin:remote-control:test`).
      registerPluginTasks();
      if (command === 'tasks') {
        for (const task of listTasks()) console.log(`${task.id}\t${task.description}`);
        break;
      }
      const contributed = getTask(command);
      if (contributed) {
        await contributed.run(args);
        break;
      }
      console.error(command ? `Unknown command: ${command}\n${USAGE}` : USAGE);
      process.exitCode = 2;
    }
  }
} catch (error) {
  if (error instanceof ProcessCancelled) {
    // Cancelled by SIGINT/SIGTERM: keep the conventional 130/143 exit code.
    process.exitCode = error.exitCode;
  } else {
    console.error(`task ${command ?? '(none)'} failed: ${error instanceof Error ? error.message : error}`);
    process.exitCode = 1;
  }
}
if (runner.cancelledBy && !process.exitCode) process.exitCode = exitCodeForSignal(runner.cancelledBy);
