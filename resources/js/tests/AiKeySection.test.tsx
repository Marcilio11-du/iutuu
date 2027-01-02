import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import AiKeySection from '../pages/profile/AiKeySection';

interface FetchCall {
    url: string;
    method: string;
    init?: RequestInit;
}

function jsonResponse(body: unknown, status = 200): Response {
    return {
        ok: status >= 200 && status < 300,
        status,
        json: async () => body,
    } as Response;
}

function mockApi() {
    const calls: FetchCall[] = [];
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
        const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
        const method = init?.method ?? 'GET';
        calls.push({ url, method, init });

        if (url === '/api/me/ai-key' && method === 'GET') {
            return jsonResponse({ configured: false, last4: null, validatedAt: null });
        }
        if (url === '/api/me/ai-key' && method === 'PUT') {
            return jsonResponse({ configured: true, last4: 'abcd', validatedAt: null });
        }
        if (url === '/api/me/ai-key' && method === 'DELETE') {
            return jsonResponse(null, 204);
        }
        throw new Error(`unexpected fetch: ${method} ${url}`);
    });
    vi.stubGlobal('fetch', fetchMock);

    return { calls, fetchMock };
}

const validKey = `AIza${'x'.repeat(31)}abcd`;
const readText = vi.fn<() => Promise<string>>();

let container: HTMLDivElement;
let root: Root;

async function flush() {
    await act(async () => {
        for (let index = 0; index < 5; index += 1) {
            await Promise.resolve();
        }
    });
}

async function renderSection() {
    await act(async () => {
        root.render(<AiKeySection />);
    });
    await flush();
}

function findButton(text: string): HTMLButtonElement {
    const button = Array.from(container.querySelectorAll('button')).find(
        (candidate) => candidate.textContent?.trim() === text,
    );
    if (!button) {
        throw new Error(`botão não encontrado: ${text}`);
    }
    return button;
}

async function clickButton(text: string) {
    const button = findButton(text);
    await act(async () => {
        button.click();
    });
    await flush();
}

beforeEach(() => {
    vi.useFakeTimers();
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.spyOn(window, 'open').mockImplementation(() => null);
    readText.mockReset();
    Object.defineProperty(navigator, 'clipboard', {
        configurable: true,
        value: { readText },
    });

    const meta = document.createElement('meta');
    meta.name = 'csrf-token';
    meta.content = 'test-csrf';
    document.head.appendChild(meta);

    container = document.createElement('div');
    document.body.appendChild(container);
    root = createRoot(container);
});

afterEach(async () => {
    await act(async () => {
        root.unmount();
    });
    container.remove();
    document.head.innerHTML = '';
    vi.useRealTimers();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

describe('AiKeySection', () => {
    it('opens AI Studio, waits, cancels and times out after ten minutes', async () => {
        mockApi();

        await renderSection();
        await clickButton('Gerar chave');

        expect(vi.mocked(window.open)).toHaveBeenCalledWith(
            'https://aistudio.google.com/apikey',
            '_blank',
            'noopener,noreferrer',
        );
        expect(container.textContent).toContain('À espera da chave…');
        expect(container.textContent).toContain('Só lemos a área de transferência');

        await clickButton('Cancelar');
        expect(container.textContent).not.toContain('À espera da chave…');
        expect(container.textContent).toContain('Espera cancelada.');

        await clickButton('Gerar chave');
        await act(async () => {
            vi.advanceTimersByTime(10 * 60 * 1000);
        });
        await flush();

        expect(container.textContent).not.toContain('À espera da chave…');
        expect(container.textContent).toContain('A espera terminou. Podes colar a chave manualmente.');
    });

    it('reads the clipboard on focus, ignores invalid content and submits a valid key', async () => {
        const { calls } = mockApi();
        readText.mockResolvedValueOnce('não é uma chave').mockResolvedValueOnce(validKey);

        await renderSection();
        await clickButton('Gerar chave');

        await act(async () => {
            window.dispatchEvent(new Event('focus'));
        });
        await flush();

        expect(readText).toHaveBeenCalledTimes(1);
        expect(calls.filter((call) => call.method === 'PUT')).toHaveLength(0);
        expect(container.textContent).not.toContain('Chave ligada');

        await act(async () => {
            document.dispatchEvent(new Event('visibilitychange'));
        });
        await flush();

        expect(readText).toHaveBeenCalledTimes(2);
        const puts = calls.filter((call) => call.method === 'PUT');
        expect(puts).toHaveLength(1);
        const put = puts[0];
        expect(put.init?.body).toBe(JSON.stringify({ api_key: validKey }));
        const headers = put.init?.headers as Record<string, string> | undefined;
        expect(headers?.['X-CSRF-TOKEN']).toBe('test-csrf');
        expect(container.textContent).toContain('Chave ligada ••••abcd');
    });

    it('explains a clipboard permission error and keeps the manual fallback available', async () => {
        const { calls } = mockApi();
        readText.mockRejectedValueOnce(new Error('permission denied'));

        await renderSection();
        await clickButton('Gerar chave');
        await act(async () => {
            window.dispatchEvent(new Event('focus'));
        });
        await flush();

        expect(container.textContent).toContain(
            'Permissão negada para ler a área de transferência. Cola a chave manualmente.',
        );
        expect(calls.filter((call) => call.method === 'PUT')).toHaveLength(0);
        expect(container.querySelector('input')).not.toBeNull();
        expect(findButton('Colar da área de transferência')).toBeTruthy();
    });
});
