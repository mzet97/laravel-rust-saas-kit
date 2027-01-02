import { mkdir, writeFile, copyFile, readFile } from 'node:fs/promises';
import { join } from 'node:path';

async function create(name) {
    if (!/^[a-z][a-z0-9-]{0,62}$/.test(name ?? '') || process.argv.length !== 3)
        throw new Error('Usage: node developer-sdk/create.mjs my-app');
    const root = join(process.cwd(), name);
    await mkdir(root);
    await mkdir(join(root, 'sdk'));
    for (const file of ['index.mjs', 'index.d.mts'])
        await copyFile(new URL(file, import.meta.url), join(root, 'sdk', file));
    const source = new URL('../examples/external-app/', import.meta.url);
    const code = await readFile(new URL('app.mjs', source), 'utf8');
    if (!code.includes('../../developer-sdk/index.mjs')) throw new Error('Unsupported starter layout');
    await writeFile(join(root, 'app.mjs'), code.replace('../../developer-sdk/index.mjs', './sdk/index.mjs'));
    await copyFile(new URL('demo.mjs', source), join(root, 'demo.mjs'));
    await copyFile(new URL('../LICENSE', import.meta.url), join(root, 'LICENSE'));
    await writeFile(join(root, '.gitignore'), '.env*\nnode_modules/\n');
    await writeFile(
        join(root, 'package.json'),
        JSON.stringify(
            { name, private: true, type: 'module', engines: { node: '>=22' }, scripts: { start: 'node demo.mjs' } },
            null,
            2,
        ) + '\n',
    );
    await writeFile(
        join(root, 'README.md'),
        '# ' +
            name +
            '\n\nLocal development only. This interactive starter keeps state in memory. Register a development client with http://127.0.0.1:<DEMO_PORT>/callback and a signed webhook at /webhook. Set PLATFORM_ORIGIN, DEMO_PORT, CLIENT_ID, CLIENT_SECRET, RELEASE_ID and BRANCH_ID in the process environment. Never commit credentials. Run npm start and follow the install link. Use a sandbox branch.\n',
    );
    console.log('Created ' + name + '. See ' + name + '/README.md for sandbox setup.');
}
create(process.argv[2]).catch((err) => {
    console.error(err.code === 'EEXIST' ? 'Destination already exists.' : err.message);
    process.exitCode = 1;
});
