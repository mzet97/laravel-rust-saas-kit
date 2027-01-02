import { build } from 'vite';
import { chromium } from '@playwright/test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
const item = {
    app_id: 5,
    client_id: 'dpc_demo',
    name: 'Sample',
    version: 1,
    api_version: 'v1',
    release_id: 9,
    scopes: 'installation.read',
    price_minor: 1001,
    currency: 'USD',
    description: 'Synthetic',
};
const props = {
    organization: { id: 11, name: 'Example' },
    branches: [
        { id: 7, name: 'North' },
        { id: 8, name: 'South' },
    ],
    installed_apps: [],
    installations: [],
};
const result = await build({
    configFile: false,
    publicDir: false,
    logLevel: 'error',
    plugins: [
        {
            name: 'fixture',
            resolveId(id) {
                if (id.endsWith('fixture.js') || id === '@inertiajs/react') return id;
            },
            load(id) {
                if (id === '@inertiajs/react') return 'export const router={reload:({onFinish})=>onFinish()}';
                if (id.endsWith('fixture.js'))
                    return (
                        'import React from "react";import {createRoot} from "react-dom/client";import Directory from "' +
                        resolve('resources/js/pages/Developer/Directory.tsx').replaceAll('\\', '/') +
                        '"; createRoot(document.getElementById("root")).render(React.createElement(Directory,' +
                        JSON.stringify(props) +
                        '))'
                    );
            },
        },
    ],
    build: { write: false, lib: { entry: 'market-fixture.js', name: 'Fixture', formats: ['iife'] } },
    define: { 'process.env.NODE_ENV': '"production"' },
});
const browser = await chromium.launch({ executablePath: process.env.DP_CHROME });
try {
    const page = await browser.newPage();
    page.setDefaultTimeout(4000);
    page.on('pageerror', (e) => console.log(e.message));
    let writes = 0;
    await page.route('**/*', (r) => {
        const req = r.request(),
            path = new URL(req.url()).pathname;
        if (path === '/') return r.fulfill({ contentType: 'text/html', body: '<div id="root"></div>' });
        if (path === '/developer/marketplace') return r.fulfill({ json: { apps: [item] } });
        if (path === '/developer/marketplace/installations') {
            const { app_id: _app, description: _description, ...terms } = item;
            assert.deepEqual(req.postDataJSON(), {
                ...terms,
                organization_id: 11,
                branch_id: 7,
                generation: 0,
                decision: 'approve',
            });
            assert.equal(req.headers()['x-xsrf-token'], 'demo');
            return r.fulfill({ status: ++writes === 1 ? 409 : 200, json: {} });
        }
        return r.abort();
    });
    await page.goto('https://kit.example/');
    await page.evaluate(() => (document.cookie = 'XSRF-TOKEN=demo'));
    await page.addScriptTag({ content: result[0].output[0].code });
    await page.locator('select').selectOption('7');
    for (const [index, accept] of [false, true, true].entries()) {
        page.once('dialog', (d) => {
            assert.match(d.message(), /North/);
            assert.match(d.message(), /installation.read/);
            return accept ? d.accept() : d.dismiss();
        });
        await page.getByText('Review and install', { exact: true }).click();
        if (!accept) assert.equal(writes, 0);
        else if (index === 1) await page.getByRole('alert').waitFor();
    }
    await page.getByText(/Installed. Connect/).waitFor();
    assert.equal(writes, 2);
    console.log('PASS cancel, stale quote, confirmed installation, CSRF');
} finally {
    await browser.close();
}
