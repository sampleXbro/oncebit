// Writes what the MCP server is built from: tools.json, the lessons tools as AgentsMesh lists them, and
// requests.json, the shapes of the messages in the MCP library that it uses.
// Usage: cd AGENTSMESH && node_modules/.bin/tsx EXPORTER ONCEBIT/src/mcp
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { rename } from './host.mjs';
import { sdk, toJSONSchema, toolList } from './mcp-parts.mjs';

/** The JSON Schema of a message. The one custom check of the library accepts anything with fields, lists too. */
function shape(name: string) {
  const { $schema, ...schema } = toJSONSchema(sdk[name], {
    target: 'draft-07', io: 'input', unrepresentable: 'any',
    override: ({ zodSchema, jsonSchema }: any) => {
      if (zodSchema._zod.def.type === 'custom') jsonSchema.type = ['object', 'array'];
    },
  });
  return schema;
}

const requests = {
  request: shape('JSONRPCRequestSchema'),
  notification: shape('JSONRPCNotificationSchema'),
  cancelled: shape('CancelledNotificationSchema'),
  task: shape('TaskMetadataSchema'),
  methods: {
    initialize: shape('InitializeRequestSchema'),
    ping: shape('PingRequestSchema'),
    'tools/list': shape('ListToolsRequestSchema'),
    'tools/call': shape('CallToolRequestSchema'),
  },
};
const save = (name: string, data: unknown) => writeFileSync(join(process.argv[2]!, name), `${rename(JSON.stringify(data, null, 1))}\n`);
save('tools.json', await toolList());
save('requests.json', requests);
