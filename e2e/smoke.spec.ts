import { createHmac } from 'node:crypto';
import { test, expect, type Page } from '@playwright/test';

const BASE = process.env.BASE_URL ?? 'http://127.0.0.1:8000';

async function enrollMfa(page: Page) {
    await expect(page.getByRole('heading', { name: 'Set up two-factor authentication' })).toBeVisible();
    const secret = await page.locator('code').first().textContent();
    if (!secret) throw new Error('MFA setup key is missing');

    const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
    const bytes: number[] = [];
    let bits = 0;
    let value = 0;
    for (const char of secret.toUpperCase().replace(/=+$/, '')) {
        const digit = alphabet.indexOf(char);
        if (digit < 0) throw new Error('MFA setup key is not base32');
        value = (value << 5) | digit;
        bits += 5;
        if (bits >= 8) {
            bits -= 8;
            bytes.push((value >> bits) & 0xff);
            value &= (1 << bits) - 1;
        }
    }

    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30_000)));
    const digest = createHmac('sha1', Buffer.from(bytes)).update(counter).digest();
    const offset = digest[digest.length - 1] & 0x0f;
    const code = ((digest.readUInt32BE(offset) & 0x7fffffff) % 1_000_000).toString().padStart(6, '0');

    await page.getByLabel('Six-digit authenticator code').fill(code);
    await page.getByRole('button', { name: 'Verify and enable MFA' }).click();
    await expect(page.getByRole('heading', { name: 'Save your recovery codes' })).toBeVisible();
    await page.getByRole('link', { name: 'Continue to dashboard' }).click();
}

test('landing, features and docs render', async ({ page }) => {
    await page.goto(BASE + '/');
    await expect(page.getByText('Ship your SaaS in Rust')).toBeVisible();
    await expect(page.getByText('100% Open Source (MIT License)')).toBeVisible();

    // Language selector switches the entire landing page cleanly without mixed copy.
    await page.locator('#locale').selectOption('pt-BR');
    await expect(
        page.getByRole('heading', { name: 'Lance seu SaaS em Rust. Pare de reconstruir as fundações.' }),
    ).toBeVisible();
    await expect(page.getByRole('heading', { name: '100% Open Source (Licença MIT)' })).toBeVisible();
    await expect(page.getByText('Ship your SaaS in Rust')).toHaveCount(0);

    await page.locator('#locale').selectOption('es-ES');
    await expect(
        page.getByRole('heading', { name: 'Lanza tu SaaS en Rust. Deja de reconstruir los cimientos.' }),
    ).toBeVisible();

    await page.locator('#locale').selectOption('en-US');
    await expect(page.getByText('Ship your SaaS in Rust')).toBeVisible();

    await page.goto(BASE + '/features');
    await expect(page.getByText('Every framework capability, mapped')).toBeVisible();

    await page.goto(BASE + '/docs/billing-and-plans');
    await expect(page.getByRole('heading', { name: 'Billing, Plans & Subscriptions' })).toBeVisible();

    // Tutorial walks end-to-end through the pager, Next.js-docs style.
    await page.goto(BASE + '/docs/getting-started');
    await expect(page.getByRole('heading', { name: 'How to use these docs' })).toBeVisible();
    await page
        .getByRole('link', { name: /Tutorial: Your First App/ })
        .last()
        .click();
    await expect(page.getByRole('heading', { name: 'Tutorial: Your First App' })).toBeVisible();
    await page
        .getByRole('link', { name: /Tutorial: Team & Billing/ })
        .last()
        .click();
    await expect(page.getByRole('heading', { name: 'Tutorial: Team & Billing' })).toBeVisible();

    // Next.js-style code examples: real file label + working Copy button.
    await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    await page.goto(BASE + '/docs/workflows-and-queues');
    await expect(page.getByText('src/workflows/onboard_user.rs')).toBeVisible();
    await page.getByRole('button', { name: 'Copy code from src/workflows/onboard_user.rs' }).click();
    await expect(page.getByRole('button', { name: 'Copy code from src/workflows/onboard_user.rs' })).toHaveText(
        'Copied',
    );
});

test('register, dashboard and project creation flow', async ({ page }) => {
    const email = `e2e-${Date.now()}@example.com`;

    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('E2E User');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Create account' }).click();
    await enrollMfa(page);

    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeVisible();

    await page.goto(BASE + '/projects');
    await page.getByPlaceholder('New project name').fill('E2E Project');
    await page.getByRole('button', { name: 'Create' }).click();
    await expect(page.getByText('E2E Project')).toBeVisible();
});

test('app shell navigates billing, files and settings', async ({ page }) => {
    const email = `e2e-app-${Date.now()}@example.com`;

    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('App User');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Create account' }).click();
    await enrollMfa(page);
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeVisible();

    await page.getByRole('link', { name: 'Billing & Usage' }).click();
    await expect(page.getByRole('heading', { name: 'Billing & Usage' })).toBeVisible();

    await page.getByRole('link', { name: 'Files' }).click();
    await expect(page.getByRole('heading', { name: 'Files' })).toBeVisible();

    await page.getByRole('link', { name: 'Workflows' }).click();
    await expect(page.getByRole('heading', { name: 'Workflows' })).toBeVisible();

    // Command palette opens with Ctrl+K and searches tenant data.
    await page.keyboard.press('Control+k');
    await expect(page.getByPlaceholder('Search projects, files, organizations…')).toBeVisible();
    await page.keyboard.press('Escape');

    await page.getByRole('link', { name: 'API Keys' }).click();
    await expect(page.getByRole('heading', { name: 'API Keys' })).toBeVisible();
    await page.getByPlaceholder('Key name (e.g. CI)').fill('e2e-key');
    await page.getByRole('button', { name: 'Create key' }).click();
    await expect(page.getByText('API key created')).toBeVisible();
});
