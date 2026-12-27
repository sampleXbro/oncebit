// Shared by the MCP exporters: the MCP library of AgentsMesh, the list of the lessons tools and a client.
import { spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { pathToFileURL } from 'node:url';
import { load } from './host.mjs';

const host = resolve(process.argv[3] ?? process.cwd());
const require = createRequire(`${host}/package.json`);
const use = (name) => import(pathToFileURL(require.resolve(name)).href);

export const sdk = await use('@modelcontextprotocol/sdk/types.js');
export const { toJSONSchema } = await use('zod/v4/core');

/** The lessons tools as the AgentsMesh server lists them. */
export async function toolList() {
  const { LESSONS_TOOL_DESCRIPTORS } = await load('mcp/tool-tables/lessons-tools');
  const { zodToMcpSchema } = await load('mcp/register');
  return LESSONS_TOOL_DESCRIPTORS.map(({ name, description, inputSchema, annotations }) => ({
    name, description, inputSchema: zodToMcpSchema(inputSchema), annotations,
  }));
}

export const request = (method, params, id = 1) => ({ jsonrpc: '2.0', id, method, params });
export const call = (name, args) => request('tools/call', { name, arguments: args });

function asksForTools(line) {
  try {
    const { success, data } = sdk.JSONRPCRequestSchema.safeParse(JSON.parse(line));
    return success && data.method === 'tools/list';
  } catch {
    return false;
  }
}

/**
 * Each line with the answers of a server in a new folder that holds these files. A call queued after the line
 * marks the end of its answers. Only the tool list is made outside that queue and may come later. `keep` gets
 * the folder of the project before it is removed.
 */
export async function record(files, lines, keep = () => {}) {
  const folder = realpathSync(mkdtempSync(join(tmpdir(), 'oncebit-mcp-')));
  for (const name of ['project', 'home', 'tmp']) mkdirSync(join(folder, name));
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(dirname(join(folder, 'project', name)), { recursive: true });
    writeFileSync(join(folder, 'project', name), text);
  }
  const env = { PATH: process.env.PATH, HOME: join(folder, 'home'), TMPDIR: join(folder, 'tmp') };
  const child = spawn(process.execPath, [join(host, 'dist/cli.js'), 'mcp'], {
    cwd: join(folder, 'project'), env, stdio: ['pipe', 'pipe', 'ignore'],
  });
  const output = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const upToHere = async () => {
    child.stdin.write(`${JSON.stringify(request('tools/call', { name: 'end' }, 'end'))}\n`);
    const before = [];
    for (;;) {
      const { value: answer, done } = await output.next();
      if (done) throw new Error('the server ended too early');
      if (JSON.parse(answer).id === 'end') return before;
      before.push(answer);
    }
  };
  const found = [];
  for (const line of lines) {
    child.stdin.write(`${line}\n`);
    const answers = await upToHere();
    while (answers.length === 0 && asksForTools(line)) answers.push(...(await upToHere()));
    found.push([line, answers]);
  }
  child.stdin.end();
  await new Promise((closed) => child.on('close', closed));
  keep(join(folder, 'project'));
  rmSync(folder, { recursive: true });
  return found;
}
