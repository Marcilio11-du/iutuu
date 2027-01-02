import { useCallback, useEffect, useRef, useState } from 'react';

const KEY_PATTERN = /^AIza[0-9A-Za-z_-]{35}$/;
const AI_STUDIO_URL = 'https://aistudio.google.com/apikey';
const WAIT_TIMEOUT_MS = 10 * 60 * 1000;

interface KeyStatus {
    configured: boolean;
    last4: string | null;
    validatedAt?: string | null;
}

async function fetchStatus(): Promise<KeyStatus> {
    const response = await fetch('/api/me/ai-key', {
        headers: { Accept: 'application/json' },
    });
    if (!response.ok) {
        throw new Error('status');
    }
    return (await response.json()) as KeyStatus;
}

export default function AiKeySection() {
    const [status, setStatus] = useState<KeyStatus | null>(null);
    const [loading, setLoading] = useState(true);
    const [waiting, setWaiting] = useState(false);
    const [manualKey, setManualKey] = useState('');
    const [sending, setSending] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [notice, setNotice] = useState<string | null>(null);
    const timerRef = useRef<number | null>(null);
    const sendingRef = useRef(false);

    const clearTimer = useCallback(() => {
        if (timerRef.current !== null) {
            window.clearTimeout(timerRef.current);
            timerRef.current = null;
        }
    }, []);

    useEffect(() => {
        let active = true;
        fetchStatus()
            .then((next) => {
                if (active) {
                    setStatus(next);
                }
            })
            .catch(() => {
                if (active) {
                    setError('Não foi possível ler o estado da chave.');
                }
            })
            .finally(() => {
                if (active) {
                    setLoading(false);
                }
            });
        return () => {
            active = false;
            clearTimer();
        };
    }, [clearTimer]);

    const submitKey = useCallback(
        async (key: string) => {
            if (!KEY_PATTERN.test(key)) {
                setError('O texto não tem o formato de uma chave do Google AI Studio.');
                return;
            }
            if (sendingRef.current) {
                return;
            }
            sendingRef.current = true;
            setSending(true);
            setError(null);
            setNotice(null);
            try {
                const response = await fetch('/api/me/ai-key', {
                    method: 'PUT',
                    headers: {
                        Accept: 'application/json',
                        'Content-Type': 'application/json',
                        'X-CSRF-TOKEN':
                            document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content ?? '',
                    },
                    body: JSON.stringify({ api_key: key }),
                });
                if (response.ok) {
                    const next = (await response.json()) as KeyStatus;
                    setStatus(next);
                    setWaiting(false);
                    clearTimer();
                    setManualKey('');
                    setNotice('Chave ligada.');
                    return;
                }
                if (response.status === 429) {
                    setError('A quota do Google AI Studio está esgotada. Tenta mais tarde.');
                } else if (response.status === 503) {
                    setError('Sem rede ou o Google AI Studio não respondeu. Tenta mais tarde.');
                } else if (response.status === 422) {
                    setError('Chave inválida. Confirma que copiaste a chave certa do Google AI Studio.');
                } else {
                    setError('Não foi possível guardar a chave.');
                }
            } catch {
                setError('Sem rede. Verifica a ligação e tenta de novo.');
            } finally {
                sendingRef.current = false;
                setSending(false);
            }
        },
        [clearTimer],
    );

    const readClipboard = useCallback(
        async (automatic: boolean) => {
            if (automatic && !waiting) {
                return;
            }
            if (!navigator.clipboard || typeof navigator.clipboard.readText !== 'function') {
                setError(
                    automatic
                        ? 'A leitura automática não está disponível neste navegador. Cola a chave manualmente.'
                        : 'A área de transferência não está disponível neste navegador.',
                );
                return;
            }
            try {
                const text = await navigator.clipboard.readText();
                if (!KEY_PATTERN.test(text)) {
                    if (!automatic) {
                        setError('O conteúdo da área de transferência não é uma chave Gemini válida.');
                    }
                    return;
                }
                await submitKey(text);
            } catch {
                setError('Permissão negada para ler a área de transferência. Cola a chave manualmente.');
            }
        },
        [submitKey, waiting],
    );

    useEffect(() => {
        if (!waiting) {
            return;
        }
        const onVisibility = () => {
            if (document.visibilityState === 'visible') {
                void readClipboard(true);
            }
        };
        const onFocus = () => {
            void readClipboard(true);
        };
        document.addEventListener('visibilitychange', onVisibility);
        window.addEventListener('focus', onFocus);
        return () => {
            document.removeEventListener('visibilitychange', onVisibility);
            window.removeEventListener('focus', onFocus);
        };
    }, [readClipboard, waiting]);

    const startGenerating = () => {
        window.open(AI_STUDIO_URL, '_blank', 'noopener,noreferrer');
        setWaiting(true);
        setError(null);
        setNotice(null);
        clearTimer();
        timerRef.current = window.setTimeout(() => {
            setWaiting(false);
            setNotice('A espera terminou. Podes colar a chave manualmente.');
        }, WAIT_TIMEOUT_MS);
    };

    const cancelWaiting = () => {
        clearTimer();
        setWaiting(false);
        setNotice('Espera cancelada.');
    };

    const removeKey = async () => {
        setError(null);
        setNotice(null);
        try {
            const response = await fetch('/api/me/ai-key', {
                method: 'DELETE',
                headers: {
                    Accept: 'application/json',
                    'X-CSRF-TOKEN': document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content ?? '',
                },
            });
            if (!response.ok) {
                setError('Não foi possível remover a chave.');
                return;
            }
            setStatus({ configured: false, last4: null, validatedAt: null });
            setNotice('Chave removida.');
        } catch {
            setError('Sem rede. Verifica a ligação e tenta de novo.');
        }
    };

    return (
        <section>
            <h2>Chave de IA</h2>

            {loading ? (
                <p>A carregar…</p>
            ) : status?.configured ? (
                <div>
                    <p>Chave ligada ••••{status.last4}</p>
                    <button type="button" onClick={startGenerating}>
                        Substituir
                    </button>
                    <button type="button" onClick={() => void removeKey()}>
                        Remover
                    </button>
                </div>
            ) : (
                <div>
                    <button type="button" onClick={startGenerating}>
                        Gerar chave
                    </button>
                </div>
            )}

            {waiting && (
                <div>
                    <p>À espera da chave…</p>
                    <ol>
                        <li>Criar chave de API</li>
                        <li>Copiar</li>
                        <li>Voltar aqui</li>
                    </ol>
                    <button type="button" onClick={cancelWaiting}>
                        Cancelar
                    </button>
                </div>
            )}

            <p>
                Só lemos a área de transferência depois de clicares em <em>Gerar chave</em> e enquanto este ecrã estiver
                à espera.
            </p>

            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    void submitKey(manualKey.trim());
                }}
            >
                <label>
                    Colar chave
                    <input
                        type="text"
                        value={manualKey}
                        onChange={(event) => setManualKey(event.target.value)}
                        autoComplete="off"
                        spellCheck={false}
                    />
                </label>
                <button type="button" onClick={() => void readClipboard(false)}>
                    Colar da área de transferência
                </button>
                <button type="submit" disabled={sending || manualKey.trim() === ''}>
                    Guardar chave
                </button>
            </form>

            {error && <p role="alert">{error}</p>}
            {notice && <p>{notice}</p>}
        </section>
    );
}
