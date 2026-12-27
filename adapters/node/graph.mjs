// The structure of `lessons.json`, version 2. The program checks the same in src/lessons/graph/schema.rs.
const object = value => value !== null && typeof value === 'object' && !Array.isArray(value);
const text = value => typeof value === 'string' && value.length > 0;
const id = value => text(value) && /^[a-z0-9-]+$/.test(value);
const list = check => value => Array.isArray(value) && value.every(check);
const ids = list(id);
const optional = check => value => value === undefined || check(value);
const date = value => text(value) &&
  /^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}:\d{2}(\.\d{1,3})?Z?)?$/.test(value);

const topic = { summary: text };
const trigger = {
  kind: value => ['file_glob', 'command_pattern', 'keyword'].includes(value),
  pattern: text,
};
const lesson = {
  rule: text,
  rationale: optional(text),
  topics: value => ids(value) && value.length > 0,
  triggers: ids,
  evidence: list(text),
  status: value => ['active', 'deprecated', 'superseded'].includes(value),
  supersededBy: optional(id),
  createdAt: date,
  scope: optional(value => value === 'always'),
};
const root = { version: value => value === 2, topics: object, triggers: object, lessons: object };

function validateRecord(value, schema, path) {
  if (!object(value)) throw new Error('Expected object at ' + path);
  for (const key of Object.keys(value)) {
    if (!Object.hasOwn(schema, key)) throw new Error('Unknown field ' + path + '.' + key);
  }
  for (const [key, valid] of Object.entries(schema)) {
    if (!valid(Object.hasOwn(value, key) ? value[key] : undefined))
      throw new Error('Missing or invalid field ' + path + '.' + key);
  }
}

// Check the entire input, including records that projection will never index.
export function validateGraph(graph) {
  if (object(graph) && graph.version !== 2) throw new Error('Expected a lessons.json of version 2');
  validateRecord(graph, root, 'lessons.json');
  for (const [group, schema] of [['topics', topic], ['triggers', trigger], ['lessons', lesson]]) {
    for (const [key, record] of Object.entries(graph[group])) {
      if (!id(key)) throw new Error('Invalid ID in ' + group);
      validateRecord(record, schema, group + '.' + key);
    }
  }
}
