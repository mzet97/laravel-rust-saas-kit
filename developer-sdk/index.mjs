import { createHash, createHmac, randomBytes, timingSafeEqual } from 'node:crypto';

function string(value, label, limit = 4096) {
    if (typeof value !== 'string' || !value.length || value.length > limit) {
        throw new TypeError('Invalid ' + label);
    }
    return value;
}

function id(value) {
    if (!Number.isSafeInteger(value) || value < 1) throw new TypeError('Invalid resource ID');
    return value;
}

export function loopbackUrl(value) {
    const url = new URL(value);
    if (
        !['http:', 'https:'].includes(url.protocol) ||
        url.hostname !== '127.0.0.1' ||
        url.username ||
        url.password ||
        url.href.includes('#') ||
        url.href.includes('?')
    ) {
        throw new TypeError('Expected an IPv4 loopback URL');
    }
    return url;
}

function httpsUrl(value) {
    const source = string(value, 'HTTPS URL', 2048);
    const authority = /^https:\/\/([^/?#]+)/.exec(source)?.[1];
    if (!authority || /[@%]/.test(authority) || /[^!-~]|[\\#]/.test(source)) {
        throw new TypeError('Expected an HTTPS URL without credentials or a fragment');
    }
    return new URL(source);
}

function boundedText(value, label, limit) {
    string(value, label, limit * 2);
    if (!value.trim() || [...value].length > limit) throw new TypeError('Invalid ' + label);
}

const authorizationFields = ['code', 'state', 'error'];

export class PlatformError extends Error {
    constructor(status) {
        super('Platform HTTP ' + status);
        this.name = 'PlatformError';
        this.status = status;
    }
}

async function request(url, { method = 'GET', body, token, empty = false } = {}) {
    const headers = { accept: 'application/json' };
    if (body !== undefined) headers['content-type'] = 'application/json';
    if (token) headers.authorization = 'Bearer ' + token;
    const payload = JSON.stringify(body);
    if (payload && Buffer.byteLength(payload) > 256 * 1024) throw new RangeError('Platform request too large');
    const response = await fetch(url, {
        method,
        headers,
        body: payload,
        redirect: 'error',
        signal: AbortSignal.timeout(10000),
    });
    if (!response.ok || empty) {
        await response.body?.cancel();
        if (!response.ok) throw new PlatformError(response.status);
        return;
    }
    const chunks = [];
    let bytes = 0;
    for await (const chunk of response.body) {
        bytes += chunk.length;
        if (bytes > 1024 * 1024) throw new RangeError('Platform response too large');
        chunks.push(chunk);
    }
    try {
        return JSON.parse(Buffer.concat(chunks).toString('utf8'));
    } catch {
        throw new Error('Invalid platform JSON');
    }
}

export class DeveloperClient {
    #origin;
    #clientId;
    #clientSecret;
    #redirectUri;
    #callback;
    #allowHttps;

    constructor({ platformOrigin, clientId, clientSecret, redirectUri, allowHttps }) {
        this.#allowHttps = allowHttps === true;
        const parseUrl = this.#allowHttps ? httpsUrl : loopbackUrl;
        const platform = parseUrl(platformOrigin);
        if (platform.pathname !== '/' || platform.href.includes('?')) {
            throw new TypeError('Expected platform origin');
        }
        this.#origin = platform.origin;
        this.#clientId = string(clientId, 'client ID');
        this.#clientSecret = string(clientSecret, 'client secret');
        const callback = parseUrl(redirectUri);
        this.#redirectUri = this.#allowHttps ? redirectUri : callback.href;
        string(this.#redirectUri, 'redirect URI', 2048);
        if (authorizationFields.some((field) => callback.searchParams.has(field))) {
            throw new TypeError('Invalid redirect URI parameters');
        }
        callback.search = callback.searchParams.toString();
        this.#callback = callback.href;
    }

    beginAuthorization({ releaseId, branchId, scope }) {
        const scopes = string(scope, 'scope', 1024).split(' ');
        const requestedScopes = new Set(scopes);
        if (
            Buffer.byteLength(scope) > 1024 ||
            scopes.length > 32 ||
            requestedScopes.size !== scopes.length ||
            scopes.some((name) => !name || /\s/.test(name))
        ) {
            throw new TypeError('Invalid scope');
        }
        const verifier = randomBytes(32).toString('base64url');
        const state = randomBytes(32).toString('base64url');
        const url = new URL('/developer/authorize', this.#origin);
        url.search = new URLSearchParams({
            response_type: 'code',
            client_id: this.#clientId,
            redirect_uri: this.#redirectUri,
            release_id: String(id(releaseId)),
            branch_id: String(id(branchId)),
            scope,
            state,
            code_challenge: createHash('sha256').update(verifier).digest('base64url'),
            code_challenge_method: 'S256',
        }).toString();

        let used = false;
        const expiresAt = Date.now() + 5 * 60 * 1000;
        const exchange = async (callbackUrl) => {
            const callback = new URL(callbackUrl);
            const params = new URLSearchParams(callback.searchParams);
            for (const field of authorizationFields) callback.searchParams.delete(field);
            if (
                used ||
                Date.now() >= expiresAt ||
                callback.href !== this.#callback ||
                params.getAll('state').length !== 1 ||
                params.get('state') !== state
            ) {
                throw new Error('Invalid authorization callback');
            }
            used = true;
            if (params.has('error') || params.getAll('code').length !== 1)
                throw new Error('Authorization declined or missing code');
            const grant = await request(this.#origin + '/api/platform/oauth/token', {
                method: 'POST',
                body: {
                    grant_type: 'authorization_code',
                    code: string(params.get('code'), 'code'),
                    client_id: this.#clientId,
                    client_secret: this.#clientSecret,
                    redirect_uri: this.#redirectUri,
                    code_verifier: verifier,
                },
            });
            if (
                grant.branch_id !== branchId ||
                typeof grant.scope !== 'string' ||
                !grant.scope.split(' ').every((granted) => requestedScopes.has(granted))
            ) {
                throw new Error('Unexpected installation authorization');
            }
            return grant;
        };
        return { url: url.href, exchange };
    }

    installation(grant) {
        return new InstallationClient(this.#origin, grant, this.#allowHttps);
    }

    managedInstallation(grant, { expiresAt, persist }) {
        if (!Number.isSafeInteger(expiresAt) || typeof persist !== 'function')
            throw new TypeError('Invalid grant storage');
        let current = { ...grant };
        let pending;
        const token = async () => {
            if (pending) return pending;
            if (Date.now() < expiresAt - 60000) return current.access_token;
            // A lost save must not cause silent reuse of the consumed refresh token.
            pending = (async () => {
                const start = Date.now();
                const next = await this.refresh(current);
                const deadline = start + next.expires_in * 1000;
                await persist({ ...next }, deadline);
                current = next;
                expiresAt = deadline;
                pending = undefined;
                return next.access_token;
            })();
            return pending;
        };
        return new InstallationClient(this.#origin, current, this.#allowHttps, token);
    }

    async refresh(grant) {
        const prior = string(grant.refresh_token, 'refresh token', 256);
        const next = await request(this.#origin + '/api/platform/oauth/token', {
            method: 'POST',
            body: {
                grant_type: 'refresh_token',
                refresh_token: prior,
                client_id: this.#clientId,
                client_secret: this.#clientSecret,
            },
        });
        if (
            ['organization_id', 'branch_id', 'installation_id', 'api_version', 'scope'].some(
                (key) => grant[key] !== next[key],
            ) ||
            string(next.refresh_token, 'refresh token', 256) === prior ||
            next.access_token === grant.access_token ||
            next.token_type !== 'Bearer' ||
            next.expires_in !== 3600
        )
            throw new Error('Unexpected refreshed authorization');
        this.installation(next);
        return next;
    }

    async revoke(token) {
        string(token, 'access token', 256);
        if (Buffer.byteLength(token) > 256) throw new TypeError('Invalid access token');
        await request(this.#origin + '/api/platform/oauth/revoke', {
            method: 'POST',
            empty: true,
            body: {
                token,
                client_id: this.#clientId,
                client_secret: this.#clientSecret,
            },
        });
    }
}

class InstallationClient {
    #base;
    #token;
    #allowHttps;

    constructor(origin, grant, allowHttps, renew) {
        if (!['v1', 'v2'].includes(grant.api_version) || String(grant.token_type).toLowerCase() !== 'bearer') {
            throw new TypeError('Unsupported installation grant');
        }
        const initial = string(grant.access_token, 'access token');
        this.#token = renew ?? (() => initial);
        this.#allowHttps = allowHttps;
        this.#base =
            origin +
            '/api/platform/' +
            grant.api_version +
            '/organizations/' +
            id(grant.organization_id) +
            '/branches/' +
            id(grant.branch_id) +
            '/installations/' +
            id(grant.installation_id);
    }

    async #request(path, method = 'GET', body) {
        return request(this.#base + path, { token: await this.#token(), method, body });
    }

    read() {
        return this.#request('');
    }
    actions() {
        return this.#request('/actions');
    }
    action(actionId) {
        return this.#request('/actions/' + id(actionId));
    }

    invoke(action, input, idempotencyKey) {
        boundedText(action, 'action', 80);
        string(idempotencyKey, 'idempotency key', 100);
        if (!idempotencyKey.trim() || Buffer.byteLength(idempotencyKey) > 100) {
            throw new TypeError('Invalid idempotency key');
        }
        if (!input || typeof input !== 'object' || Array.isArray(input)) throw new TypeError('Invalid action input');
        const serialized = JSON.stringify(input);
        if (!serialized?.startsWith('{')) throw new TypeError('Invalid action input');
        if (Buffer.byteLength(serialized) > 8192) throw new RangeError('Action input too large');
        return this.#request('/actions', 'POST', {
            action,
            input: JSON.parse(serialized),
            idempotency_key: idempotencyKey,
        });
    }

    webhooks() {
        return this.#request('/webhooks');
    }
    subscribe(topic, url) {
        boundedText(topic, 'topic', 128);
        let receiver = url;
        if (this.#allowHttps) {
            httpsUrl(receiver);
        } else {
            receiver = loopbackUrl(receiver).href;
            string(receiver, 'webhook URL', 2048);
        }
        return this.#request('/webhooks', 'POST', { topic, url: receiver });
    }
    unsubscribe(subscriptionId) {
        return this.#request('/webhooks/' + id(subscriptionId), 'DELETE');
    }

    deliveries() {
        return this.#request('/deliveries');
    }
    attempts(deliveryId) {
        return this.#request('/deliveries/' + id(deliveryId) + '/attempts');
    }

    extensions() {
        return this.#request('/extensions');
    }
    createExtension({ point, label, path }) {
        boundedText(point, 'extension point', 80);
        boundedText(label, 'extension label', 80);
        string(path, 'extension path', 256);
        if (path[0] !== '/' || path.startsWith('//') || path.includes('..') || /[^a-zA-Z0-9/._-]/.test(path)) {
            throw new TypeError('Invalid extension path');
        }
        return this.#request('/extensions', 'POST', { point, label, path });
    }
    deleteExtension(extensionId) {
        return this.#request('/extensions/' + id(extensionId), 'DELETE');
    }
    redeem(ticket) {
        if (!/^[A-Za-z0-9]{64}$/.test(string(ticket, 'launch ticket', 64))) {
            throw new TypeError('Invalid launch ticket');
        }
        return this.#request('/launches', 'POST', { ticket });
    }
}

export function verifyWebhook(rawBody, signature, secret) {
    if (
        !(rawBody instanceof Uint8Array) ||
        rawBody.byteLength > 256 * 1024 ||
        !secret ||
        typeof signature !== 'string' ||
        signature.length > 128
    )
        return false;
    const match = /^t=(\d{1,12}),v1=([a-f\d]{64})$/.exec(signature);
    if (!match || Math.abs(Math.floor(Date.now() / 1000) - Number(match[1])) > 300) return false;
    const expected = createHmac('sha256', secret)
        .update(match[1] + '.')
        .update(rawBody)
        .digest();
    return timingSafeEqual(expected, Buffer.from(match[2], 'hex'));
}
