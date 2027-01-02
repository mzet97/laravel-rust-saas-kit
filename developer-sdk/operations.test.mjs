import assert from 'node:assert/strict';
import { once } from 'node:events';
import { createServer } from 'node:http';
import test from 'node:test';
import { DeveloperClient, PlatformError } from './index.mjs';

const config = { clientId: 'synthetic-client', clientSecret: 'synthetic-secret' };
const grant = {
    access_token: 'synthetic-token',
    token_type: 'Bearer',
    expires_in: 3600,
    scope: 'actions.invoke events.manage events.read extensions.read extensions.write installation.read',
    organization_id: 3,
    branch_id: 5,
    installation_id: 17,
    api_version: 'v2',
};
const installationUrl = (version) => '/api/platform/' + version + '/organizations/3/branches/5/installations/17';

await test('installation methods use the grant version, coordinates, token and contracted wire shapes', async (t) => {
    const calls = [];
    const server = createServer(async (req, res) => {
        const chunks = [];
        for await (const chunk of req) chunks.push(chunk);
        const raw = Buffer.concat(chunks).toString();
        const expected = calls.shift();
        if (!expected) return res.writeHead(500).end();
        expected.actual = {
            method: req.method,
            path: req.url,
            authorization: req.headers.authorization,
            accept: req.headers.accept,
            contentType: req.headers['content-type'],
            body: raw ? JSON.parse(raw) : undefined,
        };
        res.writeHead(expected.status, { 'content-type': 'application/json' });
        res.end(JSON.stringify(expected.response));
    });
    server.listen(0, '127.0.0.1');
    await once(server, 'listening');
    t.after(
        () =>
            new Promise((resolve) => {
                server.close(resolve);
                server.closeAllConnections();
            }),
    );

    const platformOrigin = 'http://127.0.0.1:' + server.address().port;
    const client = new DeveloperClient({ ...config, platformOrigin, redirectUri: platformOrigin + '/callback' });
    const input = { message: 'fixture' };
    const coordinates = { organization_id: 3, branch_id: 5, installation_id: 17 };
    const action = { id: 24, action: 'sample.record', status: 'pending', output: null };
    const receiver = platformOrigin + '/webhook';
    const timestamp = '2026-01-01T12:00:00Z';
    const delivery = {
        id: 51,
        subscription_id: 43,
        event_id: 'event-1',
        topic: 'action.completed',
        status: 'delivered',
        attempts: 2,
        response_code: 200,
        updated_at: timestamp,
    };
    const attempts = [
        { attempt: 1, status: 'retrying', response_code: null, created_at: timestamp, updated_at: timestamp },
        { attempt: 2, status: 'delivered', response_code: 200, created_at: timestamp, updated_at: timestamp },
    ];
    const extensionInput = { point: 'installation.home', label: 'Sample extension', path: '/embed/sample-home' };
    const extension = {
        ...extensionInput,
        id: 67,
        installation_id: 17,
        generation: 4,
        created_at: timestamp,
        updated_at: timestamp,
    };
    const ticket = 'a'.repeat(64);

    for (const version of ['v1', 'v2']) {
        const installed = client.installation({ ...grant, api_version: version });
        const base = installationUrl(version);
        const details = { ...coordinates, api_version: version, scopes: grant.scope.split(' ') };
        if (version === 'v2') details.app = { id: 8, kind: 'service', environment: 'development' };
        const operations = [
            { call: () => installed.read(), method: 'GET', path: '', response: details },
            {
                call: () => installed.actions(),
                method: 'GET',
                path: '/actions',
                response: { actions: [action.action], approval_required: true },
            },
            {
                call: () => installed.invoke(action.action, input, 'sample-24'),
                method: 'POST',
                path: '/actions',
                body: { action: action.action, input, idempotency_key: 'sample-24' },
                response: action,
            },
            {
                call: () => installed.action(24),
                method: 'GET',
                path: '/actions/24',
                response: { ...action, status: 'completed', output: { recorded: true } },
            },
            {
                call: () => installed.subscribe('action.completed', receiver),
                method: 'POST',
                path: '/webhooks',
                body: { topic: 'action.completed', url: receiver },
                response: { id: 43, secret: 'synthetic-webhook-secret' },
            },
            {
                call: () => installed.webhooks(),
                method: 'GET',
                path: '/webhooks',
                response: [{ id: 43, topic: 'action.completed', url: receiver }],
            },
            { call: () => installed.deliveries(), method: 'GET', path: '/deliveries', response: [delivery] },
            { call: () => installed.attempts(51), method: 'GET', path: '/deliveries/51/attempts', response: attempts },
            {
                call: () => installed.unsubscribe(43),
                method: 'DELETE',
                path: '/webhooks/43',
                response: { deleted: 1 },
            },
            {
                call: () => installed.createExtension(extensionInput),
                method: 'POST',
                path: '/extensions',
                body: extensionInput,
                response: extension,
            },
            { call: () => installed.extensions(), method: 'GET', path: '/extensions', response: [extension] },
            {
                call: () => installed.redeem(ticket),
                method: 'POST',
                path: '/launches',
                body: { ticket },
                response: { ...coordinates, point: extension.point },
            },
            {
                call: () => installed.deleteExtension(67),
                method: 'DELETE',
                path: '/extensions/67',
                response: { deleted: 1 },
            },
            {
                call: () => installed.attempts(63),
                method: 'GET',
                path: '/deliveries/63/attempts',
                status: 404,
                response: { message: 'synthetic private detail' },
            },
        ];
        for (const { call, method, path, body, status = 200, response } of operations) {
            const expected = { status, response };
            calls.push(expected);
            if (status === 200) {
                assert.deepEqual(await call(), response);
            } else {
                await assert.rejects(
                    call(),
                    (error) =>
                        error instanceof PlatformError &&
                        error.status === status &&
                        error.message === 'Platform HTTP ' + status,
                );
            }
            assert.deepEqual(expected.actual, {
                method,
                path: base + path,
                authorization: 'Bearer ' + grant.access_token,
                accept: 'application/json',
                contentType: body === undefined ? undefined : 'application/json',
                body,
            });
        }
    }
    assert.equal(calls.length, 0);
});

await test('contract limits reject invalid requests before any transport call', async (t) => {
    const fetch = t.mock.method(globalThis, 'fetch', async () => new Response('{}'));
    const platformOrigin = 'http://127.0.0.1:8123';
    const client = new DeveloperClient({ ...config, platformOrigin, redirectUri: platformOrigin + '/callback' });
    const installed = client.installation(grant);
    const extension = { point: 'installation.home', label: 'Home', path: '/embed/home' };
    for (const value of [0, -1, 1.5, Infinity, Number.MAX_SAFE_INTEGER + 1, '17', '../17']) {
        assert.throws(() => installed.action(value), TypeError);
        assert.throws(() => installed.attempts(value), TypeError);
        assert.throws(() => installed.unsubscribe(value), TypeError);
        assert.throws(() => installed.deleteExtension(value), TypeError);
    }
    for (const path of [
        'x',
        '//elsewhere',
        '/a/../b',
        '/x?y=z',
        '/x#y',
        '/x%2f',
        '/x\\y',
        '/x\n',
        '/' + 'x'.repeat(256),
    ]) {
        assert.throws(() => installed.createExtension({ ...extension, path }), TypeError);
    }
    for (const ticket of ['', 'a'.repeat(63), 'a'.repeat(65), 123]) {
        assert.throws(() => installed.redeem(ticket), TypeError);
    }
    for (const key of ['', ' ', 'x'.repeat(101), 'é'.repeat(51)]) {
        assert.throws(() => installed.invoke('sample.record', {}, key), TypeError);
    }
    for (const scope of ['read read', 'read  write', 'read\twrite', 'x'.repeat(1025), 'é'.repeat(513)]) {
        assert.throws(() => client.beginAuthorization({ releaseId: 1, branchId: 5, scope }), TypeError);
    }
    const tooManyScopes = Array.from({ length: 33 }, (_, index) => 'scope.' + index).join(' ');
    assert.throws(() => client.beginAuthorization({ releaseId: 1, branchId: 5, scope: tooManyScopes }), TypeError);
    assert.throws(() => installed.invoke('x'.repeat(81), {}, 'key'), TypeError);
    assert.throws(() => installed.invoke('sample.record', [], 'key'), TypeError);
    assert.throws(() => installed.invoke('sample.record', { toJSON: () => 42 }, 'key'), TypeError);
    assert.throws(() => installed.invoke('sample.record', { text: 'x'.repeat(8192) }, 'key'), RangeError);
    assert.throws(() => installed.createExtension({ ...extension, label: '😀'.repeat(81) }), TypeError);
    assert.throws(() => installed.createExtension({ ...extension, point: 'x'.repeat(81) }), TypeError);
    assert.throws(() => installed.subscribe('x'.repeat(129), platformOrigin + '/webhook'), TypeError);
    assert.throws(() => installed.subscribe('action.completed', platformOrigin + '/' + 'x'.repeat(2048)), TypeError);
    assert.throws(() => installed.subscribe('action.completed', 'https://receiver.example.invalid/webhook'), TypeError);
    await assert.rejects(client.revoke('x'.repeat(257)), TypeError);
    assert.equal(fetch.mock.callCount(), 0);

    await installed.invoke('sample.record', { text: 'x'.repeat(8192 - '{"text":""}'.length) }, 'é'.repeat(50));
    await installed.createExtension({ ...extension, label: '😀'.repeat(80), path: '/' + 'x'.repeat(255) });
    assert.equal(fetch.mock.callCount(), 2);
});

await test('HTTPS opt-in keeps a fixed configured origin and callback and preserves registered parameters', async (t) => {
    const platformOrigin = 'https://127.0.0.1:8443';
    const redirectUri = 'https://app.example.invalid:443/callback?source=a%20b&source=c';
    const options = { ...config, platformOrigin, redirectUri };
    assert.throws(() => new DeveloperClient(options), TypeError);
    for (const badOrigin of [
        'http://127.0.0.1:8443',
        'https://kit.example.invalid/path',
        'https://kit.example.invalid/?',
        'https://kit.example.invalid/#',
        'https://user:pass@kit.example.invalid',
    ]) {
        assert.throws(
            () => new DeveloperClient({ ...options, allowHttps: true, platformOrigin: badOrigin }),
            TypeError,
        );
    }
    for (const badCallback of [
        'http://127.0.0.1:8443/callback',
        'https://app.example.invalid/callback#fragment',
        'https://app.example.invalid/callback?%73tate=fixed',
        'https://user@app.example.invalid/callback',
    ]) {
        assert.throws(() => new DeveloperClient({ ...options, allowHttps: true, redirectUri: badCallback }), TypeError);
    }

    const fetch = t.mock.method(globalThis, 'fetch', async () => Response.json(grant));
    const client = new DeveloperClient({ ...options, allowHttps: true });
    const flow = client.beginAuthorization({ releaseId: 1, branchId: 5, scope: grant.scope });
    const authorization = new URL(flow.url);
    assert.equal(authorization.origin, platformOrigin);
    assert.equal(authorization.searchParams.get('redirect_uri'), redirectUri);
    const callback = redirectUri + '&state=' + authorization.searchParams.get('state') + '&code=synthetic-code';
    for (const wrong of [
        callback.replace('app.example', 'other.example'),
        callback.replace('/callback', '/other'),
        callback.replace('source=c', 'source=d'),
        callback + '&extra=1',
        callback + '#',
    ]) {
        await assert.rejects(flow.exchange(wrong), /Invalid authorization callback/);
    }
    assert.equal(fetch.mock.callCount(), 0);
    assert.deepEqual(await flow.exchange(callback), grant);
    await assert.rejects(flow.exchange(callback), /Invalid authorization callback/);
    const [tokenUrl, request] = fetch.mock.calls[0].arguments;
    assert.equal(tokenUrl, platformOrigin + '/api/platform/oauth/token');
    assert.equal(request.redirect, 'error');
    assert.equal(JSON.parse(request.body).redirect_uri, redirectUri);

    const installed = client.installation(grant);
    assert.throws(() => installed.subscribe('action.completed', 'http://127.0.0.1:8123/webhook'), TypeError);
    const receiver = 'https://receiver.example.invalid/webhook?origin=integration';
    await installed.subscribe('action.completed', receiver);
    const [subscribeUrl, subscription] = fetch.mock.calls[1].arguments;
    assert.equal(subscribeUrl, platformOrigin + installationUrl('v2') + '/webhooks');
    assert.deepEqual(JSON.parse(subscription.body), { topic: 'action.completed', url: receiver });
    assert.equal(fetch.mock.callCount(), 2);
});
