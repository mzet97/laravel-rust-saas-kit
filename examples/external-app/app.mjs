import { createHash, randomBytes } from 'node:crypto';
import { createServer } from 'node:http';
import { DeveloperClient, loopbackUrl, verifyWebhook } from '../../developer-sdk/index.mjs';

const scope = 'actions.invoke events.manage events.read installation.read';
const maxBody = 256 * 1024;

function respond(res, status, text) {
    res.writeHead(status, { 'content-type': 'text/plain; charset=utf-8' });
    res.end(text);
}

export async function startDemo({ platformOrigin, port = 0, failFirstDelivery = false }) {
    if (loopbackUrl(platformOrigin).pathname !== '/') throw new TypeError('Expected platform origin');
    if (!Number.isInteger(port) || port < 0 || port > 65535) throw new TypeError('Invalid port');
    let origin, redirectUri, client, authorization, installation, token, pending;
    let subscribing = false;
    let subscription, organizationId;
    let exchanging = false;
    const cookieName = 'kit_demo_' + randomBytes(12).toString('hex');
    const stats = { accepted: 0, duplicates: 0, failed: 0 };
    const receipts = new Map();
    const payloads = new Set();

    async function receive(req, res) {
        if (!subscription) return respond(res, 404, 'Unknown subscription');
        const chunks = [];
        let length = 0;
        for await (const chunk of req) {
            length += chunk.length;
            if (length > maxBody) return respond(res, 413, 'Payload too large');
            chunks.push(chunk);
        }
        const raw = Buffer.concat(chunks);
        if (!verifyWebhook(raw, req.headers['x-kit-signature'], subscription.secret)) {
            return respond(res, 401, 'Invalid signature');
        }
        const eventId = req.headers['x-kit-event-id'];
        if (typeof eventId !== 'string' || !/^[A-Za-z0-9_.:-]{1,128}$/.test(eventId)) {
            return respond(res, 400, 'Invalid event ID');
        }
        let event;
        try {
            event = JSON.parse(raw);
        } catch {
            return respond(res, 400, 'Invalid event');
        }
        if (
            !event ||
            typeof event !== 'object' ||
            Array.isArray(event) ||
            event.id !== eventId ||
            event.topic !== 'action.completed' ||
            event.topic !== req.headers['x-kit-event'] ||
            event.organization_id !== organizationId ||
            event.branch_id !== authorization.branchId
        ) {
            return respond(res, 400, 'Invalid event');
        }
        const digest = createHash('sha256').update(raw).digest('hex');
        if (receipts.has(eventId) && receipts.get(eventId) !== digest) {
            return respond(res, 409, 'Conflicting event ID');
        }
        if (receipts.has(eventId) || payloads.has(digest)) {
            stats.duplicates++;
            return respond(res, 200, 'Already received');
        }
        if (failFirstDelivery && stats.failed === 0) {
            stats.failed++;
            return respond(res, 503, 'Try again');
        }
        if (receipts.size >= 10000) return respond(res, 503, 'Demo receipt capacity reached');
        receipts.set(eventId, digest);
        payloads.add(digest);
        stats.accepted++;
        return respond(res, 200, 'Received');
    }

    async function handle(req, res) {
        res.setHeader('cache-control', 'no-store');
        res.setHeader('referrer-policy', 'no-referrer');
        res.setHeader('content-security-policy', "default-src 'none'; frame-ancestors 'none'");
        if (req.headers.host !== new URL(origin).host || !req.url.startsWith('/') || req.url.length > 8192) {
            return respond(res, 400, 'Invalid request');
        }
        const url = new URL(req.url, origin);
        if (url.origin !== origin) return respond(res, 400, 'Invalid request');
        if (req.method === 'POST' && url.pathname === '/webhook') return receive(req, res);
        if (req.method === 'GET' && url.pathname === '/install') {
            if (!client || installation || exchanging) return respond(res, 409, 'Demo unavailable for installation');
            const browser = randomBytes(32).toString('base64url');
            const flow = client.beginAuthorization(authorization);
            pending = { browser, flow };
            res.setHeader(
                'set-cookie',
                cookieName + '=' + browser + '; Path=/callback; HttpOnly; SameSite=Lax; Max-Age=300',
            );
            res.writeHead(302, { location: flow.url });
            return res.end();
        }
        if (req.method === 'GET' && url.pathname === '/callback') {
            const cookies = (req.headers.cookie ?? '').split(';').map((cookie) => cookie.trim());
            if (!pending || !cookies.includes(cookieName + '=' + pending.browser)) {
                return respond(res, 400, 'Unrecognized authorization attempt');
            }
            const { flow } = pending;
            if (url.searchParams.get('state') !== new URL(flow.url).searchParams.get('state')) {
                return respond(res, 400, 'Invalid state');
            }
            pending = undefined;
            exchanging = true;
            res.setHeader('set-cookie', cookieName + '=; Path=/callback; HttpOnly; SameSite=Lax; Max-Age=0');
            try {
                const grant = await flow.exchange(url);
                installation = client.installation(grant);
                token = grant.access_token;
                organizationId = grant.organization_id;
            } catch {
                return respond(res, 400, 'Authorization failed');
            } finally {
                exchanging = false;
            }
            res.writeHead(303, { location: '/connected' });
            return res.end();
        }
        if (req.method === 'GET' && url.pathname === '/connected' && installation) {
            return respond(res, 200, 'Installation connected. Return to the demo driver.');
        }
        return respond(res, 404, 'Unknown route');
    }

    const server = createServer({ requestTimeout: 10000, headersTimeout: 5000 }, (req, res) => {
        handle(req, res).catch(() => {
            if (!res.headersSent) respond(res, 400, 'Request failed');
            else res.destroy();
        });
    });
    await new Promise((resolve, reject) => {
        server.once('error', reject);
        server.listen(port, '127.0.0.1', resolve);
    });
    origin = 'http://127.0.0.1:' + server.address().port;
    redirectUri = origin + '/callback';

    function active() {
        if (!installation) throw new Error('Complete the browser installation first');
        return installation;
    }

    return {
        origin,
        redirectUri,
        configure({ clientId, clientSecret, releaseId, branchId }) {
            if (client) throw new Error('Demo already configured');
            client = new DeveloperClient({ platformOrigin, clientId, clientSecret, redirectUri });
            authorization = { releaseId, branchId, scope };
        },
        installation: () => active().read(),
        actions: () => active().actions(),
        async subscribe() {
            if (subscription) return { id: subscription.id };
            if (subscribing) throw new Error('Subscription in progress');
            subscribing = true;
            try {
                subscription = await active().subscribe('action.completed', origin + '/webhook');
                return { id: subscription.id };
            } finally {
                subscribing = false;
            }
        },
        note: (text, idempotencyKey) => {
            if (typeof text !== 'string' || !text.length || Buffer.byteLength(text) > 500)
                throw new TypeError('Invalid note');
            return active().invoke('installation.note', { text }, idempotencyKey);
        },
        action: (id) => active().action(id),
        deliveries: () => active().deliveries(),
        attempts: (id) => active().attempts(id),
        async revoke() {
            active();
            await client.revoke(token);
        },
        stats: () => ({ ...stats }),
        close: () =>
            new Promise((resolve, reject) => {
                pending = subscription = installation = token = client = undefined;
                server.close((err) => (err ? reject(err) : resolve()));
                server.closeAllConnections();
            }),
    };
}
