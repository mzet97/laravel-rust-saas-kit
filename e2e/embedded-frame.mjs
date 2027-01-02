import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createServer } from 'node:https';
import { chromium } from '@playwright/test';

const dir = mkdtempSync(join(tmpdir(), 'kit-frame-'));
let server, browser;
try {
    execFileSync(
        process.env.DP_OPENSSL || 'openssl',
        [
            'req',
            '-x509',
            '-newkey',
            'rsa:2048',
            '-nodes',
            '-days',
            '1',
            '-subj',
            '/CN=publisher.example',
            '-keyout',
            'key.pem',
            '-out',
            'cert.pem',
        ],
        { cwd: dir, stdio: 'ignore' },
    );
    let received;
    server = createServer(
        { key: readFileSync(join(dir, 'key.pem')), cert: readFileSync(join(dir, 'cert.pem')) },
        (req, res) => {
            if (req.url === '/launch' && req.headers.host === 'localhost:' + server.address().port) {
                return res
                    .writeHead(200, {
                        'Content-Type': 'text/html',
                        'Content-Security-Policy': "default-src 'none'; frame-src " + origin,
                    })
                    .end(html);
            }
            if (req.url !== '/embedded' || req.headers.referer || req.headers.cookie) return res.writeHead(400).end();
            received = true;
            res.writeHead(200, { 'Content-Type': 'text/html' }).end(`<body><script>
            const ticket = new URLSearchParams(location.hash.slice(1)).get('ticket');
            if (self !== top && self.origin === 'null' && !document.referrer && ticket)
                document.body.dataset.ready = ticket;
        </script></body>`);
        },
    );
    await new Promise((resolve, reject) => server.once('error', reject).listen(0, '127.0.0.1', resolve));
    const origin = 'https://127.0.0.1:' + server.address().port;
    const html = readFileSync(0, 'utf8').replace('https://publisher.example/', origin + '/');
    browser = await chromium.launch({ executablePath: process.env.DP_CHROME });
    const page = await browser.newPage({ ignoreHTTPSErrors: true });
    await page.goto('https://localhost:' + server.address().port + '/launch');
    const body = page.frameLocator('iframe').locator('body[data-ready]');
    const value = await body.getAttribute('data-ready', { timeout: 5000 });
    assert.ok(received && /^[a-zA-Z0-9]{64}$/.test(value));
    process.stdout.write(value);
} finally {
    await browser?.close();
    server?.close();
    rmSync(dir, { recursive: true, force: true });
}
