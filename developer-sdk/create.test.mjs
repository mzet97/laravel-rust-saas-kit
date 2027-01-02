import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

await test('standalone app starter loads outside the repository and never overwrites projects', async (t) => {
    const cwd = await mkdtemp(join(tmpdir(), 'kit-app-'));
    t.after(() => rm(cwd, { recursive: true, force: true }));
    const run = (...args) => spawnSync(process.execPath, args, { cwd, encoding: 'utf8', timeout: 10000 });
    const cli = fileURLToPath(new URL('create.mjs', import.meta.url));
    for (const name of ['..', '../bad', '/tmp/app', 'two/parts', '']) assert.equal(run(cli, name).status, 1);
    const generated = run(cli, 'sample');
    assert.equal(generated.status, 0, generated.stderr);
    assert.equal(run(cli, 'sample').status, 1);
    const load = run(
        '--input-type=module',
        '-e',
        "import {startDemo} from './sample/app.mjs'; if(typeof startDemo!=='function')process.exit(1)",
    );
    assert.equal(load.status, 0, load.stderr);
    assert.equal(JSON.parse(await readFile(join(cwd, 'sample/package.json'), 'utf8')).private, true);
});
