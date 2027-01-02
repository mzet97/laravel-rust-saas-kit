import assert from 'node:assert/strict';
import { createHash, createHmac, randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import test from 'node:test';
import { DeveloperClient, PlatformError, verifyWebhook } from './index.mjs';
import { startDemo } from '../examples/external-app/app.mjs';

const secret = () => randomBytes(32).toString('hex');
const scope = 'actions.invoke events.manage events.read installation.read';

async function serve(t, handler) {
    const errors = [];
    const server = createServer((req, res) => {
        Promise.resolve()
            .then(() => handler(req, res))
            .catch((error) => {
                errors.push(error);
                res.writeHead(500).end();
            });
    });
    await new Promise((resolve, reject) => {
        server.once('error', reject);
        server.listen(0, '127.0.0.1', resolve);
    });
    t.after(async () => {
        await new Promise((resolve) => {
            server.close(resolve);
            server.closeAllConnections();
        });
        if (errors.length) throw errors[0];
    });
    return 'http://127.0.0.1:' + server.address().port;
}

function signed(body, key, timestamp = Math.floor(Date.now() / 1000)) {
    const digest = createHmac('sha256', key)
        .update(String(timestamp) + '.')
        .update(body)
        .digest('hex');
    return 't=' + timestamp + ',v1=' + digest;
}

await test('webhook signature covers timestamp and exact UTF-8 bytes within the allowed clock skew', () => {
    const key = secret();
    const body = Buffer.from('{ "text": "مرحبا" }');
    const modified = Buffer.from(JSON.stringify(JSON.parse(body)));
    assert.equal(verifyWebhook(body, signed(body, key), key), true);
    for (const invalid of [
        signed(modified, key),
        signed(body, secret()),
        '',
        undefined,
        signed(body, key, Math.floor(Date.now() / 1000) - 301),
        signed(body, key, Math.floor(Date.now() / 1000) + 301),
    ]) {
        assert.equal(verifyWebhook(body, invalid, key), false);
    }
});

await test('confidential client rejects unexpected origins, duplicate state, replaced callbacks and code reuse', async (t) => {
    let exchanges = 0;
    const platformOrigin = await serve(t, (_req, res) => {
        exchanges++;
        res.writeHead(400).end('provider error with sensitive details');
    });
    const redirectUri = platformOrigin + '/callback';
    const config = { platformOrigin, redirectUri, clientId: 'test-client', clientSecret: secret() };
    for (const bad of ['https://example.invalid', 'file:///tmp/files', platformOrigin + '/api']) {
        assert.throws(() => new DeveloperClient({ ...config, platformOrigin: bad }));
    }
    const client = new DeveloperClient(config);
    const flow = client.beginAuthorization({ releaseId: 1, branchId: 2, scope });
    const state = new URL(flow.url).searchParams.get('state');
    const callback = redirectUri + '?code=example&state=' + state;
    for (const invalid of [
        callback.replace('/callback', '/wrong'),
        callback + '&state=' + state,
        callback.replace(state, 'wrong-state'),
    ])
        await assert.rejects(flow.exchange(invalid));
    assert.equal(exchanges, 0);
    await assert.rejects(
        flow.exchange(callback),
        (err) => err instanceof PlatformError && err.status === 400 && !err.message.includes('sensitive'),
    );
    await assert.rejects(flow.exchange(callback));
    assert.equal(exchanges, 1);
});

await test('authorization result must match the selected branch and requested permissions', async (t) => {
    let grant = { scope, branch_id: 7 };
    const platformOrigin = await serve(t, (_req, res) => res.end(JSON.stringify(grant)));
    const redirectUri = platformOrigin + '/callback';
    const client = new DeveloperClient({ platformOrigin, redirectUri, clientId: 'synthetic', clientSecret: secret() });
    const authorize = async () => {
        const flow = client.beginAuthorization({ releaseId: 2, branchId: 4, scope });
        const state = new URL(flow.url).searchParams.get('state');
        return flow.exchange(redirectUri + '?state=' + state + '&code=synthetic');
    };
    await assert.rejects(authorize(), /Unexpected installation/);
    grant = { scope: scope + ' extensions.read', branch_id: 4 };
    await assert.rejects(authorize(), /Unexpected installation/);
});

await test('credentials never follow an HTTP redirect', async (t) => {
    let received = 0;
    const destination = await serve(t, (_req, res) => {
        received++;
        res.end();
    });
    const platformOrigin = await serve(t, (_req, res) => res.writeHead(307, { location: destination }).end());
    const client = new DeveloperClient({
        platformOrigin,
        redirectUri: platformOrigin + '/callback',
        clientId: 'synthetic',
        clientSecret: secret(),
    });
    await assert.rejects(client.revoke(secret()));
    assert.equal(received, 0);
});

await test('external app installs, receives a retried and duplicated signed event and revokes via HTTP', async (t) => {
    const clientId = 'synthetic-development-app';
    const clientSecret = secret();
    const code = secret();
    const token = secret();
    const signingKey = secret();
    const base = '/api/platform/v2/organizations/3/branches/4/installations/5';
    const key = 'synthetic-note-1';
    let demo,
        challenge,
        revoked = false;
    const requests = [];
    const platformOrigin = await serve(t, async (req, res) => {
        requests.push([req.method, req.url]);
        const chunks = [];
        for await (const chunk of req) chunks.push(chunk);
        const body = chunks.length ? JSON.parse(Buffer.concat(chunks)) : undefined;
        const json = (data) => res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(data));
        if (req.url === '/api/platform/oauth/token') {
            assert.equal(req.method, 'POST');
            assert.deepEqual(Object.keys(body).sort(), [
                'client_id',
                'client_secret',
                'code',
                'code_verifier',
                'grant_type',
                'redirect_uri',
            ]);
            assert.equal(body.client_secret, clientSecret);
            assert.equal(body.client_id, clientId);
            assert.equal(body.grant_type, 'authorization_code');
            assert.equal(body.code, code);
            assert.equal(body.redirect_uri, demo.redirectUri);
            assert.match(body.code_verifier, /^[\w-]{43,128}$/);
            assert.equal(createHash('sha256').update(body.code_verifier).digest('base64url'), challenge);
            return json({
                access_token: token,
                token_type: 'Bearer',
                expires_in: 3600,
                scope,
                api_version: 'v2',
                installation_id: 5,
                organization_id: 3,
                branch_id: 4,
            });
        }
        if (req.url === '/api/platform/oauth/revoke') {
            assert.equal(req.method, 'POST');
            assert.deepEqual(body, { client_id: clientId, client_secret: clientSecret, token });
            revoked = true;
            return res.writeHead(204).end();
        }
        assert.equal(req.headers.authorization, 'Bearer ' + token);
        if (revoked) return res.writeHead(401).end();
        if (req.method === 'GET' && req.url === base) {
            return json({ organization_id: 3, branch_id: 4, installation_id: 5, scopes: scope });
        }
        if (req.method === 'POST' && req.url === base + '/webhooks') {
            assert.deepEqual(body, { topic: 'action.completed', url: demo.origin + '/webhook' });
            return json({ id: 8, secret: signingKey });
        }
        if (req.method === 'POST' && req.url === base + '/actions') {
            assert.deepEqual(body, { action: 'installation.note', input: { text: 'demo' }, idempotency_key: key });
            return json({ id: 9, status: 'pending' });
        }
        if (req.method === 'GET' && req.url === base + '/actions/9') return json({ id: 9, status: 'completed' });
        if (req.method === 'GET' && req.url === base + '/deliveries') return json([{ status: 'delivered' }]);
        throw new Error('Unexpected platform route');
    });
    demo = await startDemo({ platformOrigin, failFirstDelivery: true });
    t.after(() => demo.close());
    demo.configure({ clientId, clientSecret, releaseId: 6, branchId: 4 });
    const begin = await fetch(demo.origin + '/install', { redirect: 'manual' });
    assert.equal(begin.status, 302);
    const cookie = begin.headers.get('set-cookie').split(';')[0];
    const auth = new URL(begin.headers.get('location'));
    assert.equal(auth.origin + auth.pathname, platformOrigin + '/developer/authorize');
    challenge = auth.searchParams.get('code_challenge');
    const state = auth.searchParams.get('state');
    assert.match(state, /^[\w-]{43}$/);
    assert.deepEqual(Object.fromEntries(auth.searchParams), {
        response_type: 'code',
        client_id: clientId,
        redirect_uri: demo.redirectUri,
        release_id: '6',
        branch_id: '4',
        scope,
        state,
        code_challenge: challenge,
        code_challenge_method: 'S256',
    });
    const callback = demo.redirectUri + '?code=' + code + '&state=' + state;
    const get = (url, headers) => fetch(url, { headers, redirect: 'manual' });
    assert.equal((await get(callback)).status, 400);
    assert.equal((await get(callback.replace(state, 'wrong'), { cookie })).status, 400);
    assert.equal(requests.length, 0);
    const connected = await get(callback, { cookie });
    assert.equal(connected.status, 303);
    assert.equal(connected.headers.get('location'), '/connected');
    assert.equal((await get(callback, { cookie })).status, 400);
    assert.equal((await demo.installation()).installation_id, 5);
    assert.deepEqual(await demo.subscribe(), { id: 8 });
    assert.deepEqual(await demo.note('demo', key), { id: 9, status: 'pending' });
    assert.equal((await demo.action(9)).status, 'completed');

    const payload = JSON.stringify({
        id: 'sample-9',
        topic: 'action.completed',
        organization_id: 3,
        branch_id: 4,
        data: { id: 9 },
    });
    const send = (body, signature, eventId = 'sample-9') =>
        fetch(demo.origin + '/webhook', {
            method: 'POST',
            headers: { 'x-kit-signature': signature, 'x-kit-event-id': eventId, 'x-kit-event': 'action.completed' },
            body,
        });
    assert.equal((await send(payload, signed(payload, secret()))).status, 401);
    assert.equal((await send(payload, signed(payload, signingKey), 'wrong-id')).status, 400);
    const foreign = JSON.stringify({ ...JSON.parse(payload), organization_id: 99 });
    assert.equal((await send(foreign, signed(foreign, signingKey))).status, 400);
    assert.equal((await send(payload, signed(payload, signingKey))).status, 503);
    assert.equal((await send(payload, signed(payload, signingKey))).status, 200);
    assert.equal((await send(payload, signed(payload, signingKey))).status, 200);
    assert.deepEqual(demo.stats(), { accepted: 1, duplicates: 1, failed: 1 });
    assert.deepEqual(await demo.deliveries(), [{ status: 'delivered' }]);
    await demo.revoke();
    await assert.rejects(demo.installation(), (err) => err.status === 401);
});

await test('refresh preserves the installation and rejects a substituted branch', async (t) => {
    const grant = {
        organization_id: 1,
        branch_id: 7,
        installation_id: 5,
        scope: 'installation.read',
        api_version: 'v1',
        access_token: secret(),
        refresh_token: secret(),
        token_type: 'Bearer',
        expires_in: 3600,
    };
    let substitute = false;
    const platformOrigin = await serve(t, async (req, res) => {
        assert.equal(req.url, '/api/platform/oauth/token');
        const chunks = [];
        for await (const part of req) chunks.push(part);
        const body = JSON.parse(Buffer.concat(chunks));
        assert.equal(body.grant_type, 'refresh_token');
        assert.equal(body.refresh_token, grant.refresh_token);
        assert.equal(body.scope, undefined);
        res.writeHead(200, { 'content-type': 'application/json' }).end(
            JSON.stringify({
                ...grant,
                branch_id: substitute ? 8 : 7,
                refresh_token: secret(),
                access_token: secret(),
            }),
        );
    });
    const client = new DeveloperClient({
        platformOrigin,
        redirectUri: platformOrigin + '/callback',
        clientId: 'synthetic',
        clientSecret: secret(),
    });
    assert.notEqual((await client.refresh(grant)).refresh_token, grant.refresh_token);
    substitute = true;
    await assert.rejects(client.refresh(grant), /Unexpected refreshed/);
});

await test('managed installation rotates once for parallel reads and persists before use', async (t) => {
    const grant = {
        organization_id: 1,
        branch_id: 7,
        installation_id: 5,
        scope: 'installation.read',
        api_version: 'v1',
        access_token: secret(),
        refresh_token: secret(),
        token_type: 'Bearer',
        expires_in: 3600,
    };
    const rotated = { ...grant, access_token: secret(), refresh_token: secret() };
    let renewals = 0,
        reads = 0,
        saves = 0;
    const platformOrigin = await serve(t, async (req, res) => {
        if (req.url === '/api/platform/oauth/token') {
            renewals++;
            req.resume();
            return res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(rotated));
        }
        assert.equal(saves, 1);
        assert.equal(req.headers.authorization, 'Bearer ' + rotated.access_token);
        reads++;
        res.writeHead(200, { 'content-type': 'application/json' }).end('{}');
    });
    const client = new DeveloperClient({
        platformOrigin,
        redirectUri: platformOrigin + '/callback',
        clientId: 'synthetic',
        clientSecret: secret(),
    });
    const api = client.managedInstallation(grant, {
        expiresAt: 0,
        persist: async (next, deadline) => {
            assert.deepEqual(next, rotated);
            assert.ok(deadline > Date.now());
            saves++;
        },
    });
    await Promise.all([api.read(), api.read()]);
    assert.deepEqual([renewals, saves, reads], [1, 1, 2]);
    const broken = client.managedInstallation(grant, {
        expiresAt: 0,
        persist: async () => {
            throw new Error('Storage unavailable');
        },
    });
    await assert.rejects(broken.read(), /Storage unavailable/);
    await assert.rejects(broken.read(), /Storage unavailable/);
    assert.deepEqual([renewals, saves, reads], [2, 1, 2]);
});
