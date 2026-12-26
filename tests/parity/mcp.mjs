// A small MCP client: starts `<program> mcp`, sends requests and collects the answers.
import { createInterface } from 'node:readline';

const HELLO = {
  protocolVersion: '2025-06-18',
  capabilities: {},
  clientInfo: { name: 'parity', version: '1.0.0' },
};

/**
 * Answers of an MCP server for a list of requests, after the usual greeting. A request is one of
 *   { tool, args }     a tool call
 *   { method, params } any other request
 *   { raw, id }        this line as it is; without `id` no answer is expected
 *   { atOnce: [...] }  some of these, sent without waiting for an answer in between
 *   { step }           a step that `act` does while the server runs
 * An answer nobody asked for is recorded too.
 */
export async function talk(side, command, requests, options, act) {
  const child = side.start([...command, 'mcp'], options);
  const answers = [];
  const waiting = new Map();
  let stderr = '';
  let sent = 0;
  child.stderr.setEncoding('utf8').on('data', (chunk) => (stderr += chunk));
  createInterface({ input: child.stdout }).on('line', (line) => {
    let message;
    try {
      message = JSON.parse(line);
    } catch {
      answers.push({ notJson: line });
      return;
    }
    const done = waiting.get(message.id);
    waiting.delete(message.id);
    if (done) done(message);
    else answers.push({ notAsked: message });
  });
  const closed = new Promise((done) => child.on('close', (code, signal) => done(code ?? signal)));
  const gone = closed.then((status) => ({ closed: status }));
  const later = (ms, value) => new Promise((done) => setTimeout(done, ms, value).unref());
  const send = (message) => child.stdin.write(`${typeof message === 'string' ? message : JSON.stringify(message)}\n`);
  const ask = (id, message) => {
    const answer = new Promise((done) => waiting.set(id, done));
    send(message);
    return Promise.race([answer, gone, later(20_000, { timeout: true })]);
  };
  const perform = (request) => {
    if (request.step) return act(request.step);
    if (request.raw !== undefined) {
      const line = side.fill(request.raw);
      return request.id === undefined ? void send(line) : ask(request.id, line);
    }
    const { tool, args, method = 'tools/call' } = request;
    const params = tool === undefined ? request.params : { name: tool, arguments: args };
    sent += 1;
    return ask(sent, { jsonrpc: '2.0', id: sent, method, params: side.fill(params) });
  };
  child.stdin.on('error', () => {});
  answers.push(await ask(0, { jsonrpc: '2.0', id: 0, method: 'initialize', params: HELLO }));
  send({ jsonrpc: '2.0', method: 'notifications/initialized' });
  for (const request of requests) {
    const found = await Promise.all((request.atOnce ?? [request]).map(perform));
    answers.push(...found.filter((answer) => answer !== undefined));
  }
  child.stdin.end();
  const status = await Promise.race([closed, later(5_000, 'still running')]);
  if (status === 'still running') child.kill();
  return { status, stdout: answers.map((a) => JSON.stringify(a, null, 1)).join('\n'), stderr };
}
