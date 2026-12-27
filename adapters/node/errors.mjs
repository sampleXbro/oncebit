// One class for everything that can go wrong with the program, so that a host can tell the cases apart.

/**
 * `code` stays the same between versions: `PROGRAM_MISSING`, `TIMEOUT`, `WRONG_VERSION`, or the code of a refused
 * command such as `UNKNOWN_LESSON`, else `FAILED`. The message is for people and may change.
 */
export class OncebitError extends Error {
  constructor(message, { code = 'FAILED', cause, ...more } = {}) {
    super(message, cause === undefined ? undefined : { cause });
    Object.assign(this, { name: 'OncebitError', code }, more);
  }
}
