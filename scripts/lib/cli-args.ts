/** Small strict CLI parser shared by repository scripts. */

export type CliArgs = {
  values: Map<string, string>;
  flags: Set<string>;
  positionals: string[];
};

export function cliFailure(tool: string, message: string): never {
  throw new Error(`${tool}: ${message}`);
}

export function parseCliArgs(
  argv: string[],
  options: {
    values: readonly string[];
    flags?: readonly string[];
    allowPositionals?: boolean;
  },
): CliArgs {
  const valueNames = new Set(options.values);
  const flagNames = new Set(options.flags ?? []);
  const values = new Map<string, string>();
  const flags = new Set<string>();
  const positionals: string[] = [];
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index] as string;
    if (!argument.startsWith('-')) {
      if (!options.allowPositionals) throw new Error(`unexpected positional argument: ${argument}`);
      positionals.push(argument);
      continue;
    }
    const separator = argument.indexOf('=');
    const name = separator < 0 ? argument : argument.slice(0, separator);
    const inline = separator < 0 ? undefined : argument.slice(separator + 1);
    if (flagNames.has(name)) {
      if (inline !== undefined) throw new Error(`${name} does not take a value`);
      if (flags.has(name)) throw new Error(`duplicate ${name}`);
      flags.add(name);
      continue;
    }
    if (!valueNames.has(name)) throw new Error(`unknown option: ${name}`);
    if (values.has(name)) throw new Error(`duplicate ${name}`);
    let value = inline;
    if (value === undefined) {
      index += 1;
      value = argv[index];
    }
    if (value === undefined || value.startsWith('--')) throw new Error(`${name} requires a value`);
    values.set(name, value);
  }
  return { values, flags, positionals };
}

export function integerOption(
  parsed: CliArgs,
  name: string,
  fallback: number,
  range: { min: number; max: number },
): number {
  const raw = parsed.values.get(name);
  const value = raw === undefined ? fallback : Number(raw);
  if (!Number.isInteger(value) || value < range.min || value > range.max) {
    throw new Error(`${name} must be an integer between ${range.min} and ${range.max}`);
  }
  return value;
}

export function enumOption<T extends string>(
  parsed: CliArgs,
  name: string,
  fallback: T,
  allowed: readonly T[],
): T {
  const value = (parsed.values.get(name) ?? fallback) as T;
  if (!allowed.includes(value)) throw new Error(`${name} must be one of: ${allowed.join(', ')}`);
  return value;
}

export function requiredOption(parsed: CliArgs, name: string): string {
  const value = parsed.values.get(name);
  if (!value) throw new Error(`${name} is required`);
  return value;
}
