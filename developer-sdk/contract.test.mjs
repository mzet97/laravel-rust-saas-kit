import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const compare = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
const file = new URL('../specs/032-developer-platform/contracts/openapi.json', import.meta.url);
const spec = JSON.parse(readFileSync(file, 'utf8'));
const { schemas, securitySchemes } = spec.components;
const base =
    '/api/platform/{version}/organizations/{organization_id}/branches/{branch_id}/installations/{installation_id}';

function resolve(pointer) {
    assert.match(pointer, /^#\//, 'The contract must resolve offline');
    return pointer
        .slice(2)
        .split('/')
        .reduce((target, part) => {
            const key = part.replaceAll('~1', '/').replaceAll('~0', '~');
            assert.ok(Object.hasOwn(target, key), `Unresolved reference ${pointer}`);
            return target[key];
        }, spec);
}

function inspect(node, visit) {
    if (node === null || typeof node !== 'object') return;
    visit(node);
    for (const child of Object.values(node)) inspect(child, visit);
}

function operations(item) {
    return Object.entries(item).filter(([key]) => key !== 'parameters');
}

await test('OpenAPI 3.1 document resolves every reference and describes each response', () => {
    assert.equal(spec.openapi, '3.1.0');
    assert.ok(spec.info.title && spec.info.version);
    inspect(spec, (node) => {
        if (node.$ref) resolve(node.$ref);
    });
    const seen = new Set();
    for (const [path, item] of Object.entries({ ...spec.paths, ...spec.webhooks })) {
        for (const [method, op] of operations(item)) {
            assert.match(op.operationId, /^[a-z][a-zA-Z0-9]*$/);
            assert.ok(!seen.has(op.operationId), op.operationId);
            seen.add(op.operationId);
            const success = op.responses['200'] ?? op.responses['2XX'];
            assert.ok(success, `${method} ${path} missing success response`);
            for (const [status, response] of Object.entries(op.responses)) {
                assert.match(status, /^(?:[1-5](?:\d\d|XX)|default)$/);
                assert.ok((response.$ref ? resolve(response.$ref) : response).description);
            }
            const requiredPath = [...path.matchAll(/\{([^}]+)\}/g)].map((match) => match[1]).sort(compare);
            const parameters = [...(item.parameters ?? []), ...(op.parameters ?? [])].map((p) =>
                p.$ref ? resolve(p.$ref) : p,
            );
            const pathParams = parameters.filter((p) => p.in === 'path');
            assert.deepEqual(pathParams.map((p) => p.name).sort(compare), requiredPath, path);
            assert.ok(pathParams.every((p) => p.required === true && p.schema));
            if (method === 'post') assert.equal(op.requestBody.required, true);
        }
    }
});

await test('every public operation has its expected authentication boundary', () => {
    /** @type {Array<[string, string, string[]]>} */
    const appRoutes = [
        ['get', '', ['installation.read']],
        ['get', '/actions', ['actions.invoke']],
        ['post', '/actions', ['actions.invoke']],
        ['get', '/actions/{action_id}', ['actions.invoke']],
        ['get', '/extensions', ['extensions.read']],
        ['post', '/extensions', ['extensions.read', 'extensions.write']],
        ['delete', '/extensions/{id}', ['extensions.read', 'extensions.write']],
        ['post', '/launches', ['extensions.read']],
        ['get', '/webhooks', ['events.manage']],
        ['post', '/webhooks', ['events.manage']],
        ['delete', '/webhooks/{id}', ['events.manage']],
        ['get', '/deliveries', ['events.manage']],
        ['get', '/deliveries/{id}/attempts', ['events.manage']],
    ];
    const publicPaths = [
        'get /api/platform/openapi.json',
        'get /developer/authorize',
        'post /api/platform/oauth/token',
        'post /api/platform/oauth/revoke',
    ];
    const actual = Object.entries(spec.paths).flatMap(([path, item]) =>
        operations(item).map(([method]) => `${method} ${path}`),
    );
    const expected = appRoutes.map(([method, path]) => `${method} ${base}${path}`);
    assert.deepEqual(actual.sort(compare), [...expected, ...publicPaths].sort(compare));
    const flow = securitySchemes.InstallationOAuth.flows.authorizationCode;
    assert.equal(flow.authorizationUrl, '/developer/authorize');
    assert.equal(flow.tokenUrl, '/api/platform/oauth/token');
    for (const [method, path, scopes] of appRoutes) {
        const op = spec.paths[base + path][method];
        assert.deepEqual(op.security, [{ InstallationOAuth: scopes }]);
        assert.ok(scopes.every((scope) => Object.hasOwn(flow.scopes, scope)));
        for (const status of [401, 403, 404, 429]) assert.ok(op.responses[status]);
    }
    assert.deepEqual(spec.paths[flow.authorizationUrl].get.security, [{ KitSession: [] }]);
    assert.deepEqual(spec.paths['/api/platform/openapi.json'].get.security, []);
});

await test('authorization requires S256 and both token endpoints accept confidential client credentials', () => {
    const consent = spec.paths['/developer/authorize'].get;
    const query = Object.fromEntries(
        consent.parameters.map((p) => {
            assert.equal(p.in, 'query');
            assert.equal(p.required, true);
            return [p.name, p.schema];
        }),
    );
    assert.deepEqual(
        Object.keys(query).sort(compare),
        [
            'response_type',
            'client_id',
            'redirect_uri',
            'release_id',
            'branch_id',
            'scope',
            'state',
            'code_challenge',
            'code_challenge_method',
        ].sort(compare),
    );
    assert.equal(query.code_challenge_method.const, 'S256');
    assert.equal(query.response_type.const, 'code');
    for (const [endpoint, fields] of Object.entries({
        token: ['client_id', 'client_secret', 'code', 'code_verifier', 'grant_type', 'redirect_uri'],
        revoke: ['client_id', 'client_secret', 'token'],
    })) {
        const op = spec.paths['/api/platform/oauth/' + endpoint].post;
        assert.deepEqual(op.security, []);
        const error = resolve(op.responses[400].$ref).content['application/json'].schema;
        assert.deepEqual(error.required, ['error']);
        assert.ok(error.properties.error.enum.includes('invalid_client'));
        assert.ok(op.responses[429]);
        const content = op.requestBody.content;
        const body = resolve(content['application/json'].schema.$ref);
        const schema = endpoint === 'token' ? resolve(body.oneOf[0].$ref) : body;
        if (endpoint === 'token') {
            const renew = resolve(body.oneOf[1].$ref);
            assert.equal(renew.properties.grant_type.const, 'refresh_token');
            assert.equal(renew.properties.refresh_token.writeOnly, true);
            assert.equal(renew.additionalProperties, false);
        }
        assert.deepEqual(content['application/json'], content['application/x-www-form-urlencoded']);
        assert.deepEqual([...schema.required].sort(compare), fields.sort(compare));
        assert.equal(schema.properties.client_secret.writeOnly, true);
    }
    assert.equal(schemas.TokenResponse.properties.token_type.const, 'Bearer');
    assert.deepEqual([...schemas.TokenResponse.required].sort(compare), [
        'access_token',
        'api_version',
        'branch_id',
        'expires_in',
        'installation_id',
        'organization_id',
        'refresh_token',
        'scope',
        'token_type',
    ]);
});

await test('installation version selects an unambiguous response and preserves v1 fields', () => {
    const response = spec.paths[base].get.responses[200].content['application/json'].schema;
    assert.deepEqual(
        response.oneOf.map((s) => resolve(s.$ref)),
        [schemas.InstallationV1, schemas.InstallationV2],
    );
    assert.deepEqual(spec.components.parameters.version.schema.enum, ['v1', 'v2']);
    const { InstallationV1: v1, InstallationV2: v2 } = schemas;
    assert.deepEqual([...v1.required].sort(compare), [
        'api_version',
        'branch_id',
        'installation_id',
        'organization_id',
        'scopes',
    ]);
    assert.deepEqual([...v2.required].sort(compare), [...v1.required, 'app'].sort(compare));
    for (const name of v1.required.filter((n) => n !== 'api_version')) {
        assert.deepEqual(v1.properties[name], v2.properties[name]);
    }
    assert.equal(v1.properties.api_version.const, 'v1');
    assert.equal(v2.properties.api_version.const, 'v2');
    assert.deepEqual([...v2.properties.app.required].sort(compare), ['environment', 'id', 'kind']);
});

await test('action approval, ticket exchange and delivery contracts expose the external app inputs', () => {
    assert.equal(schemas.Actions.properties.approval_required.const, true);
    assert.deepEqual(schemas.Action.properties.status.enum, ['pending', 'denied', 'completed']);
    assert.deepEqual(schemas.Action.properties.output.type, ['object', 'null']);
    const key = schemas.Proposal.properties.idempotency_key;
    assert.deepEqual([key.minLength, key.maxLength], [1, 100]);
    const note = schemas.Proposal.allOf.find((rule) => rule.if.properties.action.const === 'installation.note');
    assert.equal(note.then.properties.input.properties.text['x-maxBytes'], 500);
    assert.deepEqual(schemas.LaunchRequest.required, ['ticket']);
    const ticket = schemas.LaunchRequest.properties.ticket;
    assert.deepEqual([ticket.minLength, ticket.maxLength], [64, 64]);
    const delivery = spec.webhooks.installationEvent.post;
    assert.deepEqual(delivery.parameters.map((p) => p.name).sort(compare), [
        'X-Kit-Event',
        'X-Kit-Event-Id',
        'X-Kit-Signature',
    ]);
    assert.ok(delivery.parameters.every((p) => p.in === 'header' && p.required));
    const event = resolve(delivery.requestBody.content['application/json'].schema.$ref);
    assert.deepEqual([...event.required].sort(compare), ['branch_id', 'data', 'id', 'organization_id', 'topic']);
    assert.equal(spec.paths[base + '/deliveries'].get.responses[200].content['application/json'].schema.maxItems, 50);
    const attempts =
        spec.paths[base + '/deliveries/{id}/attempts'].get.responses[200].content['application/json'].schema;
    assert.equal(attempts.maxItems, 3);
    assert.deepEqual(resolve(attempts.items.$ref).required, [
        'attempt',
        'status',
        'response_code',
        'created_at',
        'updated_at',
    ]);
});
