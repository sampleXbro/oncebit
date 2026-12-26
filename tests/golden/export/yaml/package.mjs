// The `yaml` package of the checked-out AgentsMesh.
import { createRequire } from 'node:module';

export const YAML = createRequire(`${process.argv[3] ?? process.cwd()}/package.json`)('yaml');
