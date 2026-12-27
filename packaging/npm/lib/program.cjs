// Where the program for this system is. Each system has a package of its own, and npm installs only the one that fits.
'use strict';
const { optionalDependencies } = require('../package.json');

/** The absolute path of the program. Throws with a text for people when it is not installed. */
exports.programPath = function programPath() {
  const system = `${process.platform}-${process.arch}`;
  const name = Object.keys(optionalDependencies).find((dependency) => dependency.endsWith(`/${system}`));
  if (!name) throw new Error(`there is no program for ${system}. Build it from source: cargo install --locked --git https://github.com/sampleXbro/oncebit`);
  try {
    return require.resolve(`${name}/oncebit${process.platform === 'win32' ? '.exe' : ''}`);
  } catch {
    throw new Error(
      `the package ${name} is missing. Install oncebit again on this computer, with optional dependencies: ` +
      'without --no-optional or --omit=optional, and not from a node_modules folder of another system.',
    );
  }
};
