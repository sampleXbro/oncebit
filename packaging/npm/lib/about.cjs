// The data of this package. A bundler puts a file into a program only when a plain `require` names it, and
// `import … with { type: 'json' }` does not work in every Node.js 18.
'use strict';
exports.version = require('../package.json').version;
exports.tools = require('../tools.json');
