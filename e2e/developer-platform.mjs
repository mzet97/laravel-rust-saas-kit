import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHmac, randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { hrtime } from 'node:process';
import { createInterface } from 'node:readline';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

import { startDemo } from '../examples/external-app/app.mjs';

const scopes = 'actions.invoke events.manage events.read installation.read';
const cliMode = process.argv.includes('--cli');
let stage = 'configuration';

// Keep error output independent of Playwright's call logs, page contents and OAuth callback URLs.
class DriverError extends Error {}

function configuration() {
    let base;
    try {
        base = new URL(process.env.BASE_URL);
    } catch {
        throw new DriverError('Set BASE_URL to the ephemeral Kit IPv4 loopback origin');
    }
    if (
        base.hostname !== '127.0.0.1' ||
        !['http:', 'https:'].includes(base.protocol) ||
        base.href !== base.origin + '/'
    ) {
        throw new DriverError('BASE_URL must be a bare 127.0.0.1 HTTP(S) origin');
    }
    const port = Number(process.env.DEMO_PORT);
    if (
        !/^[1-9]\d{0,4}$/.test(process.env.DEMO_PORT ?? '') ||
        port > 65535 ||
        Number(base.port || (base.protocol === 'https:' ? 443 : 80)) === port
    ) {
        throw new DriverError('DEMO_PORT must be a distinct unused TCP port from 1 to 65535');
    }
    const webhook = 'http://127.0.0.1:' + port + '/webhook';
    if (process.env.DEVELOPER_LOCAL_WEBHOOK !== webhook) {
        throw new DriverError('Set DEVELOPER_LOCAL_WEBHOOK to the exact demo /webhook URL');
    }
    return { base: base.origin, port };
}

function totp(secret) {
    const bytes = [];
    let bits = 0;
    let value = 0;
    for (const char of secret.trim().toUpperCase().replace(/=+$/, '')) {
        const digit = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567'.indexOf(char);
        assert.ok(digit >= 0);
        value = (value << 5) | digit;
        bits += 5;
        if (bits >= 8) {
            bits -= 8;
            bytes.push(value >> bits);
            value &= (1 << bits) - 1;
        }
    }
    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30000)));
    const digest = createHmac('sha1', Buffer.from(bytes)).update(counter).digest();
    const offset = digest.at(-1) & 15;
    return String((digest.readUInt32BE(offset) & 0x7fffffff) % 1000000).padStart(6, '0');
}

async function signIn(page, base) {
    await page.goto(base + '/login');
    await page.getByLabel('Email').fill('test@example.com');
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.getByRole('heading', { name: 'Set up two-factor authentication' }).waitFor();
    const key = await page.locator('code').first().innerText();
    await page.getByLabel('Six-digit authenticator code').fill(totp(key));
    await page.getByRole('button', { name: 'Verify and enable MFA' }).click();
    await page.getByRole('heading', { name: 'Save your recovery codes' }).waitFor();
    await page.getByRole('link', { name: 'Continue to dashboard' }).click();
    await page.waitForURL(base + '/dashboard');
}

// Keep this page on the Kit origin while a second page navigates to the external app.
async function kit(page, method, path, body, { status = 200, redirectTo } = {}) {
    const result = await page.evaluate(
        async ({ method, path, body, redirectTo }) => {
            const headers = { Accept: 'application/json' };
            if (method !== 'GET') {
                const token = document.cookie.split('; ').find((part) => part.startsWith('XSRF-TOKEN='));
                if (!token) return { csrfMissing: true };
                headers['X-XSRF-TOKEN'] = decodeURIComponent(token.slice('XSRF-TOKEN='.length));
            }
            if (body !== undefined) headers['Content-Type'] = 'application/json';
            const response = await fetch(path, {
                method,
                headers,
                body: JSON.stringify(body),
                mode: 'same-origin',
                credentials: 'same-origin',
                redirect: redirectTo ? 'follow' : 'error',
                signal: AbortSignal.timeout(15000),
            });
            const json =
                response.ok && !redirectTo && response.headers.get('content-type')?.includes('application/json');
            return {
                status: response.status,
                redirected: response.redirected,
                path: new URL(response.url).pathname,
                data: json ? await response.json() : undefined,
            };
        },
        { method, path, body, redirectTo },
    );
    if (result.csrfMissing) throw new DriverError(method + ' ' + path + ' is missing the session CSRF cookie');
    if (result.status !== status) throw new DriverError(method + ' ' + path + ' returned HTTP ' + result.status);
    if (redirectTo) {
        assert.ok(result.redirected && result.path === redirectTo);
    } else {
        assert.ok(result.data !== undefined, 'Expected JSON');
    }
    return result.data;
}

async function submit(page, base, label, path, status = 200, method = 'POST') {
    const [response] = await Promise.all([
        page.waitForResponse((r) => r.url() === base + path && r.request().method() === method),
        page.getByRole('button', { name: label, exact: true }).click(),
    ]);
    if (response.status() !== status) throw new DriverError(label + ' returned HTTP ' + response.status());
    return response.json();
}

async function readTimes(demo, installationId) {
    const milliseconds = [];
    for (let i = 0; i < 12; i++) {
        const start = hrtime.bigint();
        const result = await demo.installation();
        milliseconds.push(Number(hrtime.bigint() - start) / 1e6);
        assert.equal(result.installation_id, installationId);
    }
    milliseconds.sort((a, b) => a - b);
    const round = (ms) => Number(ms.toFixed(2));
    return {
        count: milliseconds.length,
        min_ms: round(milliseconds[0]),
        median_ms: round((milliseconds[5] + milliseconds[6]) / 2),
        max_ms: round(milliseconds.at(-1)),
    };
}

async function decideNote(page, base, appName, note, proposalId, button) {
    await page.goto(base + '/developer');
    await page.getByRole('button', { name: /^Installations/ }).click();
    await page.getByText(appName, { exact: true }).first().waitFor();
    const proposal = page.getByRole('listitem').filter({
        has: page.getByText('Proposal #' + proposalId + ' ·', { exact: false }),
    });
    await proposal.getByText(note, { exact: false }).waitFor();
    page.once('dialog', (dialog) => dialog.accept());
    const [decision] = await Promise.all([
        page.waitForResponse(
            (response) =>
                response.url() === base + '/developer/actions/' + proposalId + '/decision' &&
                response.request().method() === 'POST',
        ),
        proposal.getByRole('button', { name: button, exact: true }).click(),
    ]);
    assert.equal(decision.status(), 200);
    await proposal.waitFor({ state: 'hidden' });
}

async function waitForDelivery(demo, subscriptionId, approvedId) {
    const start = hrtime.bigint();
    while (Number(hrtime.bigint() - start) / 1e9 < 90) {
        // Poll receiver memory first to avoid consuming the installation's read quota while waiting for the worker.
        const { accepted, failed } = demo.stats();
        if (accepted > 0) {
            assert.equal(failed, 1);
            assert.equal(accepted, 1);
            const deliveries = (await demo.deliveries()).filter((row) => row.subscription_id === subscriptionId);
            assert.ok(deliveries.length <= 1, 'Expected one logical event for the repeated proposal');
            const [row] = deliveries;
            if (row?.status === 'delivered') {
                assert.equal(row.topic, 'action.completed');
                assert.equal(row.attempts, 2);
                assert.equal(row.response_code, 200);
                assert.equal(row.event_id, 'action-' + approvedId);
                const history = await demo.attempts(row.id);
                assert.deepEqual(
                    history.map((a) => [a.attempt, a.status, a.response_code]),
                    [
                        [1, 'retrying', 503],
                        [2, 'delivered', 200],
                    ],
                );
                return { attempts: row.attempts, first_http: history[0].response_code, final_http: row.response_code };
            }
        }
        await delay(500);
    }
    const stats = demo.stats();
    throw new DriverError(
        'Retry deadline expired (receiver failures ' + stats.failed + ', accepted ' + stats.accepted + ')',
    );
}

// Exercise the documented terminal commands with a separate process and an explicit environment.
function terminalDemo(base, port) {
    const origin = 'http://127.0.0.1:' + port;
    let child, closed, output;

    async function readLine() {
        const controller = new AbortController();
        try {
            const line = await Promise.race([output.next(), delay(15000, null, { signal: controller.signal })]);
            if (!line || line.done) throw new DriverError('The demo CLI did not answer');
            return line.value;
        } finally {
            controller.abort();
        }
    }

    return {
        origin,
        redirectUri: origin + '/callback',
        async configure({ clientId, clientSecret, releaseId, branchId }) {
            const file = fileURLToPath(new URL('../examples/external-app/demo.mjs', import.meta.url));
            child = spawn(process.execPath, [file], {
                windowsHide: true,
                env: {
                    PLATFORM_ORIGIN: base,
                    DEMO_PORT: String(port),
                    CLIENT_ID: clientId,
                    CLIENT_SECRET: clientSecret,
                    RELEASE_ID: String(releaseId),
                    BRANCH_ID: String(branchId),
                },
            });
            closed = once(child, 'close');
            output = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
            child.stderr.resume();
            assert.ok((await readLine()).includes(origin + '/install'));
            assert.ok((await readLine()).startsWith('Commands:'));
        },
        async command(line) {
            child.stdin.write(line + '\n');
            return readLine();
        },
        async verifyRevocation() {
            assert.equal(await this.command('revoke'), 'Token revoked');
            const rejected = once(child.stderr, 'data', { signal: AbortSignal.timeout(15000) });
            child.stdin.write('read\n');
            const [error] = await rejected;
            assert.match(error.toString(), /Command failed 401/);
        },
        async close() {
            if (!child || child.exitCode !== null) return;
            child.stdin.end('quit\n');
            const timeout = setTimeout(() => child.kill(), 5000);
            try {
                const [code] = await closed;
                assert.equal(code, 0);
            } finally {
                clearTimeout(timeout);
            }
        },
    };
}

async function exerciseTerminal(page, base, demo, name, branchId) {
    stage = 'standalone CLI discovery and subscription';
    const read = await demo.command('read');
    assert.ok(read.includes('branch_id: ' + branchId + ' }'));
    const id = Number(/installation_id: (\d+)/.exec(read)?.[1]);
    assert.ok(Number.isSafeInteger(id) && id > 0);
    const actions = await demo.command('actions');
    assert.ok(actions.includes('installation.note') && actions.includes('approval_required: true'));
    assert.match(await demo.command('subscribe'), /^Subscription \d+$/);
    stage = 'standalone CLI action approval and delivery';
    const note = 'Synthetic CLI note ' + randomUUID();
    const proposal = /^Action (\d+) pending$/.exec(await demo.command('note ' + note));
    assert.ok(proposal);
    await decideNote(page, base, name, note, proposal[1], 'Approve action');
    assert.equal(await demo.command('action ' + proposal[1]), 'Status completed');
    const deadline = Date.now() + 30000;
    while (true) {
        const stats = await demo.command('stats');
        if (stats.includes('accepted: 1, duplicates: 0, failed: 0')) break;
        if (Date.now() >= deadline) throw new DriverError('The CLI did not receive one signed event');
        await delay(500);
    }
    assert.equal(await demo.command('deliveries'), 'Deliveries 1');
    stage = 'standalone CLI revocation';
    await demo.verifyRevocation();
    await uninstall(page, base, id);
    return { result: 'passed', mode: 'cli', action: 'completed', accepted: 1, after_revocation: 401 };
}

async function scenario(context, base, demo) {
    const page = await context.newPage();
    stage = 'seeded login and MFA enrollment';
    await signIn(page, base);
    stage = 'published API schema';
    const contract = await kit(page, 'GET', '/api/platform/openapi.json');
    assert.equal(contract.openapi, '3.1.0');
    assert.ok(Object.keys(contract.paths).some((route) => route.endsWith('/deliveries/{id}/attempts')));
    stage = 'developer dashboard';
    const [dashboard] = await Promise.all([
        page.waitForResponse((r) => r.url() === base + '/developer' && r.request().method() === 'GET'),
        page.locator('a[href="/developer"]:visible').click(),
    ]);
    assert.equal(dashboard.status(), 200);
    await page.waitForURL(base + '/developer');
    await page.getByRole('heading', { name: 'Developer dashboard', exact: true }).waitFor();

    stage = 'developer enrollment and registration';
    const run = randomUUID();
    const name = 'E2E agent ' + run;
    await submit(page, base, 'Enroll as a developer', '/developer/accounts');
    await page.getByLabel('Application name').fill(name);
    await page.getByLabel('Visibility').selectOption('private');
    await page.getByLabel('Application kind').selectOption('agent');
    const app = await submit(page, base, 'Create application', '/developer/apps');
    assert.equal(app.kind, 'agent');
    assert.equal(app.visibility, 'private');
    await page.getByRole('heading', { name, exact: true }).waitFor();

    stage = 'draft release form and permissions';
    await page.getByText('Draft release', { exact: true }).click();
    await page.getByLabel('Release description').fill('Synthetic approval test');
    for (const scope of scopes.split(' ')) {
        await page.getByRole('checkbox', { name: scope, exact: true }).check();
    }
    const release = await submit(page, base, 'Create draft', '/developer/apps/' + app.id + '/releases');
    assert.equal(release.status, 'draft');
    assert.equal(release.scopes, scopes);
    await page.getByText('Release #' + release.id + ' · API v1', { exact: false }).waitFor();

    stage = 'development client and one-time secret';
    await page.getByText('Add OAuth client', { exact: true }).click();
    await page.getByLabel('Client environment').selectOption('development');
    await page.getByLabel('Callback URL').fill(demo.redirectUri);
    const client = await submit(page, base, 'Create client', '/developer/clients', 201);
    const dialog = page.getByRole('dialog', { name: 'Save your client secret' });
    await dialog.getByText(client.client_id, { exact: true }).waitFor();
    assert.equal(await dialog.locator('dd').last().textContent(), client.client_secret);
    await dialog.getByRole('button', { name: 'Close secret' }).click();
    await dialog.waitFor({ state: 'detached' });
    await page.getByText(client.client_id, { exact: true }).waitFor();
    assert.ok(!(await page.locator('body').innerText()).includes(client.client_secret));

    stage = 'test tenant and branch forms';
    await page.getByRole('button', { name: /^Installations/ }).click();
    await page.getByLabel('Sandbox name').fill('E2E sandbox ' + run);
    const sandbox = await submit(page, base, 'Create sandbox', '/developer/sandboxes');
    await page.getByText('Organization #' + sandbox.organization_id, { exact: true }).waitFor();
    await kit(page, 'POST', '/organizations/' + sandbox.organization_id + '/switch', {}, { redirectTo: '/dashboard' });
    await page.goto(base + '/developer');
    await page.getByRole('button', { name: /^Installations/ }).click();
    await page.getByLabel('Branch name').fill('E2E branch');
    const branch = await submit(page, base, 'Create branch', '/developer/branches');
    assert.equal(branch.organization_id, sandbox.organization_id);
    await page.getByText('E2E branch', { exact: true }).waitFor();
    await demo.configure({
        clientId: client.client_id,
        clientSecret: client.client_secret,
        releaseId: release.id,
        branchId: branch.id,
    });

    stage = 'browser consent and external callback';
    const installationPage = await context.newPage();
    await installationPage.goto(demo.origin + '/install');
    const consent = new URL(installationPage.url());
    assert.equal(consent.origin + consent.pathname, base + '/developer/authorize');
    await installationPage.getByText(name, { exact: false }).first().waitFor();
    await installationPage.getByRole('button', { name: /approve|allow|authorize|^install/i }).click();
    await installationPage.waitForURL(demo.origin + '/connected');
    await installationPage.getByText('Installation connected. Return to the demo driver.').waitFor();
    if (cliMode) return exerciseTerminal(page, base, demo, name, branch.id);

    stage = 'installation binding and read timings';
    const installation = await demo.installation();
    assert.ok(Number.isSafeInteger(installation.installation_id) && installation.installation_id > 0);
    assert.equal(installation.branch_id, branch.id);
    assert.equal(installation.organization_id, sandbox.organization_id);
    const granted = Array.isArray(installation.scopes) ? installation.scopes : installation.scopes.split(/\s+/);
    assert.deepEqual(
        [...granted].sort((a, b) => String(a).localeCompare(String(b))),
        scopes.split(' '),
    );
    const reads = await readTimes(demo, installation.installation_id);

    stage = 'authorized action discovery';
    const { actions, approval_required } = await demo.actions();
    assert.equal(approval_required, true);
    assert.ok(Array.isArray(actions) && actions.includes('installation.note'));

    stage = 'webhook subscription and pending note for denial';
    const subscription = await demo.subscribe();
    const deniedNote = 'Synthetic note to deny ' + run;
    const deniedKey = randomUUID();
    const denied = await demo.note(deniedNote, deniedKey);
    assert.equal(denied.status, 'pending');
    assert.equal((await demo.action(denied.id)).status, 'pending');

    stage = 'manager denial and idempotent replay';
    await decideNote(page, base, name, deniedNote, denied.id, 'Deny action');
    const denial = { id: denied.id, action: 'installation.note', status: 'denied', output: null };
    assert.deepEqual(await demo.action(denied.id), denial);
    assert.deepEqual(await demo.note(deniedNote, deniedKey), denial);
    assert.deepEqual(await demo.deliveries(), []);
    assert.deepEqual(demo.stats(), { accepted: 0, duplicates: 0, failed: 0 });

    stage = 'pending note for approval';
    const note = 'Synthetic note ' + run;
    const proposal = await demo.note(note, run);
    assert.notEqual(proposal.id, denied.id);
    assert.equal(proposal.status, 'pending');
    assert.equal((await demo.action(proposal.id)).status, 'pending');
    stage = 'manager approval and idempotent replay';
    await decideNote(page, base, name, note, proposal.id, 'Approve action');
    assert.equal((await demo.action(proposal.id)).status, 'completed');
    const replay = await demo.note(note, run);
    assert.equal(replay.id, proposal.id);
    assert.equal((await demo.action(replay.id)).status, 'completed');
    stage = 'signed delivery and retry';
    const delivery = await waitForDelivery(demo, subscription.id, proposal.id);
    assert.deepEqual(await demo.action(denied.id), denial);

    stage = 'manager delivery history';
    await page.goto(base + '/developer');
    await page.getByRole('button', { name: 'Activity', exact: true }).click();
    await page.getByText(/delivered · Attempts 2 · HTTP 200/).waitFor();

    stage = 'token revocation';
    await demo.revoke();
    await assert.rejects(
        () => demo.installation(),
        (err) => err.name === 'PlatformError' && err.status === 401,
    );
    await assert.rejects(
        () => demo.actions(),
        (err) => err.name === 'PlatformError' && err.status === 401,
    );
    await uninstall(page, base, installation.installation_id);
    return {
        result: 'passed',
        installation_reads: reads,
        action_discovery: { actions, approval_required },
        denied_note: denial.status,
        webhook: delivery,
        receiver: demo.stats(),
    };
}

async function uninstall(page, base, installationId) {
    stage = 'tenant uninstall';
    await page.getByRole('button', { name: /^Installations/ }).click();
    page.once('dialog', (dialog) => dialog.accept());
    const removed = await submit(page, base, 'Uninstall', '/developer/installations/' + installationId, 200, 'DELETE');
    await page.getByText('uninstalled', { exact: true }).waitFor();
    assert.equal(removed.id, installationId);
    assert.equal(removed.status, 'uninstalled');
    const list = await kit(page, 'GET', '/developer/installations');
    assert.equal(list.find((row) => row.id === removed.id)?.status, 'uninstalled');
}

async function main() {
    const { base, port } = configuration();
    stage = 'Playwright availability';
    const { chromium } = await import('@playwright/test');
    stage = 'demo listener';
    const demo = cliMode
        ? terminalDemo(base, port)
        : await startDemo({ platformOrigin: base, port, failFirstDelivery: true });
    try {
        stage = 'isolated Chromium launch';
        // Chromium's proxy also covers redirects, preconnects and browser-initiated background traffic.
        const browser = await chromium.launch({
            headless: true,
            args: [
                '--proxy-server=http://blocked.invalid:80',
                '--proxy-bypass-list=127.0.0.1',
                '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1',
            ],
        });
        try {
            const context = await browser.newContext({ serviceWorkers: 'block', locale: 'en-US' });
            context.setDefaultTimeout(15000);
            const origins = new Set([base, demo.origin]);
            await context.route('**/*', (route) =>
                origins.has(new URL(route.request().url()).origin) ? route.continue() : route.abort('blockedbyclient'),
            );
            await context.routeWebSocket('**/*', (socket) => socket.close());
            return await scenario(context, base, demo);
        } finally {
            await browser.close();
        }
    } finally {
        await demo.close();
    }
}

try {
    console.log(JSON.stringify(await main()));
} catch (error) {
    const detail =
        error instanceof DriverError
            ? error.message
            : error?.name === 'PlatformError' && Number.isInteger(error.status)
              ? 'platform HTTP ' + error.status
              : 'check the fixture, UI and response contract for this step';
    console.error('Developer platform E2E failed during ' + stage + ' (' + detail + ')');
    process.exitCode = 1;
}
