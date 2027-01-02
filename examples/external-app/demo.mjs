import { randomUUID } from 'node:crypto';
import { createInterface } from 'node:readline/promises';
import { startDemo } from './app.mjs';

async function main() {
    const env = process.env;
    for (const name of ['PLATFORM_ORIGIN', 'CLIENT_ID', 'CLIENT_SECRET', 'RELEASE_ID', 'BRANCH_ID', 'DEMO_PORT']) {
        if (!env[name]) throw new Error('Missing ' + name);
    }
    const demo = await startDemo({ platformOrigin: env.PLATFORM_ORIGIN, port: Number(env.DEMO_PORT) });
    const terminal = createInterface({ input: process.stdin, output: process.stdout });
    try {
        demo.configure({
            clientId: env.CLIENT_ID,
            clientSecret: env.CLIENT_SECRET,
            releaseId: Number(env.RELEASE_ID),
            branchId: Number(env.BRANCH_ID),
        });
        console.log('Open %s/install and approve access in the Kit browser.', demo.origin);
        console.log('Commands: read, actions, subscribe, note <text>, action <id>, deliveries, stats, revoke, quit');
        for await (const line of terminal) {
            const [command, ...args] = line.trim().split(/\s+/);
            try {
                switch (command) {
                    case 'read': {
                        const { installation_id, organization_id, branch_id } = await demo.installation();
                        console.log({ installation_id, organization_id, branch_id });
                        break;
                    }
                    case 'actions': {
                        const { actions, approval_required } = await demo.actions();
                        console.log({ actions, approval_required });
                        break;
                    }
                    case 'subscribe':
                        console.log('Subscription', (await demo.subscribe()).id);
                        break;
                    case 'note': {
                        const result = await demo.note(args.join(' '), randomUUID());
                        console.log('Action', result.id, result.status);
                        break;
                    }
                    case 'action':
                        console.log('Status', (await demo.action(Number(args[0]))).status);
                        break;
                    case 'deliveries': {
                        const result = await demo.deliveries();
                        const list = Array.isArray(result) ? result : result.deliveries;
                        console.log('Deliveries', Array.isArray(list) ? list.length : 'received');
                        break;
                    }
                    case 'stats':
                        console.log(demo.stats());
                        break;
                    case 'revoke':
                        await demo.revoke();
                        console.log('Token revoked');
                        break;
                    case 'quit':
                        return;
                    default:
                        console.log('Unknown command');
                }
            } catch (error) {
                console.error('Command failed', error.status ?? '');
            }
        }
    } finally {
        terminal.close();
        await demo.close();
    }
}

main().catch(() => {
    console.error('Check the demo environment and loopback port.');
    process.exitCode = 1;
});
