// What the original Pot hands to its plugins, rebuilt on one native function:
// __host(name, json) -> json. Runs inside QuickJS, which has no browser objects of its own.
(() => {
    const host = __host;
    delete globalThis.__host;
    const call = (name, arg) => {
        const r = JSON.parse(host(name, JSON.stringify(arg ?? null)));
        if (r && r.error !== undefined) throw new Error(r.error);
        return r?.ok;
    };
    const define = (name, value) => { if (globalThis[name] === undefined) globalThis[name] = value; };
    globalThis.window = globalThis.self = globalThis.global = globalThis;

    // ---- text and bytes
    const ABC = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
    const toBase64 = b => {
        const out = [];
        for (let i = 0; i < b.length; i += 3) {
            const n = b[i] << 16 | (b[i + 1] ?? 0) << 8 | (b[i + 2] ?? 0);
            out.push(ABC[n >> 18] + ABC[n >> 12 & 63] + (i + 1 < b.length ? ABC[n >> 6 & 63] : '=') + (i + 2 < b.length ? ABC[n & 63] : '='));
        }
        return out.join('');
    };
    const fromBase64 = s => {
        const map = fromBase64.map ??= Object.fromEntries([...ABC].map((c, i) => [c, i]).concat([['-', 62], ['_', 63]]));
        s = String(s).replace(/[\s=]/g, '');
        const out = new Uint8Array(s.length * 3 >> 2);
        let bits = 0, n = 0, at = 0;
        for (const c of s) {
            if (map[c] === undefined) throw new Error('invalid base64');
            n = n << 6 | map[c];
            if ((bits += 6) >= 8) out[at++] = n >> (bits -= 8) & 255;
        }
        return out;
    };
    define('btoa', s => toBase64(Uint8Array.from(String(s), c => {
        if (c.charCodeAt(0) > 255) throw new Error('character out of range');
        return c.charCodeAt(0);
    })));
    define('atob', s => { let r = ''; for (const b of fromBase64(s)) r += String.fromCharCode(b); return r; });
    const encode = s => {
        const e = unescape(encodeURIComponent(String(s).replace(/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/g, '\uFFFD')));
        const b = new Uint8Array(e.length);
        for (let i = 0; i < e.length; i++) b[i] = e.charCodeAt(i);
        return b;
    };
    const bytes = v => v instanceof Uint8Array ? v : v instanceof ArrayBuffer ? new Uint8Array(v) : ArrayBuffer.isView(v) ? new Uint8Array(v.buffer, v.byteOffset, v.byteLength) : Array.isArray(v) ? Uint8Array.from(v) : encode(v ?? '');
    define('TextEncoder', class { encoding = 'utf-8'; encode(s = '') { return encode(s); } });
    define('TextDecoder', class { constructor(label = 'utf-8') { this.encoding = label; } decode(v) { return v === undefined ? '' : call('decode', { data: toBase64(bytes(v)), label: this.encoding }); } });

    // ---- small browser pieces
    class Params {
        #list = [];
        constructor(init) {
            if (typeof init === 'string') {
                for (const p of init.replace(/^\?/, '').split('&').filter(Boolean)) {
                    const [k, v = ''] = p.replace(/\+/g, ' ').split(/=(.*)/s);
                    this.#list.push([decodeURIComponent(k), decodeURIComponent(v)]);
                }
            } else if (init) {
                for (const [k, v] of init[Symbol.iterator] ? init : Object.entries(init)) this.append(k, v);
            }
        }
        append(k, v) { this.#list.push([String(k), String(v)]); }
        delete(k) { this.#list = this.#list.filter(p => p[0] !== k); }
        set(k, v) { const p = this.#list.find(p => p[0] === k); if (p) p[1] = String(v); else this.append(k, v); }
        get(k) { return this.#list.find(p => p[0] === k)?.[1] ?? null; }
        getAll(k) { return this.#list.filter(p => p[0] === k).map(p => p[1]); }
        has(k) { return this.#list.some(p => p[0] === k); }
        sort() { this.#list.sort((a, b) => a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0); }
        forEach(f) { this.#list.forEach(([k, v]) => f(v, k, this)); }
        keys() { return this.#list.map(p => p[0]).values(); }
        values() { return this.#list.map(p => p[1]).values(); }
        entries() { return this.#list.map(p => [...p]).values(); }
        [Symbol.iterator]() { return this.entries(); }
        toString() { const e = s => encodeURIComponent(s).replace(/%20/g, '+').replace(/[!'()~]/g, c => '%' + c.charCodeAt(0).toString(16).toUpperCase()); return this.#list.map(([k, v]) => e(k) + '=' + e(v)).join('&'); }
    }
    define('URLSearchParams', Params);
    define('URL', class {
        constructor(url, base) {
            let m = /^([a-z][a-z0-9+.-]*:)\/\/([^/?#]*)([^?#]*)(\?[^#]*)?(#.*)?$/i.exec(url);
            if (!m && base) { const b = new URL(base); m = /^([a-z][a-z0-9+.-]*:)\/\/([^/?#]*)([^?#]*)(\?[^#]*)?(#.*)?$/i.exec(b.origin + (url.startsWith('/') ? '' : b.pathname.replace(/[^/]*$/, '')) + url); }
            if (!m) throw new TypeError('Invalid URL');
            [, this.protocol, this.host, this.pathname, this.search = '', this.hash = ''] = m;
            this.pathname ||= '/';
            [this.hostname, this.port = ''] = this.host.split(':');
            this.origin = this.protocol + '//' + this.host;
            this.searchParams = new Params(this.search);
        }
        get href() { const q = this.searchParams.toString(); return this.origin + this.pathname + (q ? '?' + q : '') + this.hash; }
        toString() { return this.href; }
        toJSON() { return this.href; }
    });
    const random = n => fromBase64(call('random', n));
    define('crypto', {
        getRandomValues(a) { bytes(a).set(random(a.byteLength)); return a; },
        randomUUID() { const b = random(16); b[6] = b[6] & 15 | 64; b[8] = b[8] & 63 | 128; const h = [...b].map(x => x.toString(16).padStart(2, '0')).join(''); return [h.slice(0, 8), h.slice(8, 12), h.slice(12, 16), h.slice(16, 20), h.slice(20)].join('-'); },
    });
    const log = (...a) => call('log', a.map(x => typeof x === 'string' ? x : x instanceof Error ? String(x) : JSON.stringify(x)).join(' '));
    define('console', { log, info: log, warn: log, error: log, debug: log, trace: log });
    define('performance', { now: () => Date.now() });
    define('structuredClone', v => JSON.parse(JSON.stringify(v)));
    define('navigator', { userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', language: 'zh-CN' });
    define('AbortController', class { signal = { aborted: false, addEventListener() {}, removeEventListener() {} }; abort() { this.signal.aborted = true; } });
    define('queueMicrotask', f => { Promise.resolve().then(f); });

    // ---- timers: the native side sleeps, then calls __tick
    let timers = [], timerId = 0;
    const later = (f, ms, args, every) => { timers.push({ id: ++timerId, at: Date.now() + Math.max(0, +ms || 0), f, args, every }); return timerId; };
    define('setTimeout', (f, ms, ...a) => later(f, ms, a));
    define('setInterval', (f, ms, ...a) => later(f, ms, a, Math.max(10, +ms || 0)));
    globalThis.clearTimeout = globalThis.clearInterval = id => { timers = timers.filter(t => t.id !== id); };
    // Runs what is due; returns the wait until the next timer, or -1 without any.
    globalThis.__tick = () => {
        const now = Date.now();
        const due = timers.filter(t => t.at <= now);
        timers = timers.filter(t => t.at > now);
        for (const t of due) {
            if (t.every) timers.push({ ...t, at: now + t.every });
            t.f(...t.args);
        }
        return timers.length ? Math.max(0, Math.min(...timers.map(t => t.at)) - Date.now()) : -1;
    };

    // ---- HTTP, in the shape of Tauri's client and of window.fetch
    class FormData { list = []; append(k, v, name) { this.list.push([k, v, name]); } set(k, v, name) { this.list = this.list.filter(p => p[0] !== k); this.append(k, v, name); } get(k) { return this.list.find(p => p[0] === k)?.[1] ?? null; } }
    class Blob { constructor(parts = [], o = {}) { const all = parts.map(p => p instanceof Blob ? p.data : bytes(p)); this.data = new Uint8Array(all.reduce((n, p) => n + p.length, 0)); all.reduce((at, p) => (this.data.set(p, at), at + p.length), 0); this.type = o.type ?? ''; this.size = this.data.length; } async arrayBuffer() { return this.data.buffer; } async text() { return new TextDecoder().decode(this.data); } }
    define('FormData', FormData);
    define('Blob', Blob);
    define('File', class extends Blob { constructor(parts, name, o) { super(parts, o); this.name = name; } });
    const Body = {
        json: payload => ({ type: 'Json', payload }), text: payload => ({ type: 'Text', payload }), bytes: payload => ({ type: 'Bytes', payload }),
        form: data => ({ type: 'Form', payload: data instanceof FormData ? Object.fromEntries(data.list.map(([k, v]) => [k, v])) : data }),
    };
    const ResponseType = { JSON: 1, Text: 2, Binary: 3 };

    const multipart = (parts, boundary) => new Blob(parts.flatMap(([k, v, name]) => {
        const file = v instanceof Blob ? v.data : v?.file !== undefined ? (typeof v.file === 'string' ? fromBase64(call('readBinary', { path: v.file })) : bytes(v.file)) : null;
        const fileName = name ?? v?.name ?? v?.fileName ?? 'file';
        return ['--', boundary, '\r\nContent-Disposition: form-data; name="', k, '"', ...(file ? [`; filename="${fileName}"\r\nContent-Type: ${v.mime ?? (v.type || 'application/octet-stream')}`] : []), '\r\n\r\n', file ?? String(v), '\r\n'];
    }).concat(['--', boundary, '--\r\n'])).data;

    function pack(body, headers) {
        const has = Object.keys(headers).find(k => k.toLowerCase() === 'content-type');
        const type = t => { if (!has) headers['Content-Type'] = t; };
        const parts = list => { if (has) delete headers[has]; const b = 'pot' + crypto.randomUUID().replace(/-/g, ''); headers['Content-Type'] = 'multipart/form-data; boundary=' + b; return multipart(list, b); };
        if (body === undefined || body === null) return null;
        if (typeof body === 'object' && typeof body.type === 'string' && 'payload' in body) {
            const p = body.payload;
            switch (body.type) {
                case 'Json': type('application/json'); return encode(JSON.stringify(p));
                case 'Text': type('text/plain;charset=UTF-8'); return encode(p);
                case 'Bytes': return bytes(p);
                case 'Form': {
                    const list = Object.entries(p).filter(e => e[1] !== undefined && e[1] !== null);
                    if (list.some(([, v]) => typeof v === 'object') || has && /multipart/i.test(headers[has])) return parts(list);
                    type('application/x-www-form-urlencoded');
                    return encode(new Params(list).toString());
                }
            }
        }
        if (body instanceof FormData) return parts(body.list);
        if (body instanceof Params) { type('application/x-www-form-urlencoded;charset=UTF-8'); return encode(body.toString()); }
        if (body instanceof Blob) { if (body.type) type(body.type); return body.data; }
        if (typeof body === 'string') { type('text/plain;charset=UTF-8'); return encode(body); }
        return bytes(body);
    }
    function send(url, o = {}, binary) {
        const headers = {};
        const given = o.headers ?? {};
        for (const [k, v] of given instanceof Map || given.entries && typeof given.entries === 'function' ? given.entries() : Object.entries(given)) if (v !== undefined && v !== null) headers[k] = String(v);
        const body = pack(o.body, headers);
        url = String(url);
        const query = Object.entries(o.query ?? {});
        if (query.length) url += (url.includes('?') ? '&' : '?') + new Params(query).toString();
        const seconds = typeof o.timeout === 'object' ? o.timeout?.secs : o.timeout;
        return call('fetch', { url, method: (o.method ?? 'GET').toUpperCase(), headers: Object.entries(headers), body: body && toBase64(body), timeout: seconds ? seconds * 1000 : 60000, binary });
    }
    async function tauriFetch(url, o = {}) {
        const kind = o.responseType ?? 1;
        const r = send(url, o, kind === 3);
        let data = kind === 3 ? [...fromBase64(r.body)] : r.body;
        if (kind === 1) {
            try { data = JSON.parse(data); } catch (e) { if (r.status >= 200 && r.status < 300 && data !== '') throw new Error(`failed to parse response \`${data}\` as JSON: ${e.message}; try setting the \`responseType\` option to \`ResponseType.Text\` or \`ResponseType.Binary\` if the API does not return a JSON response.`); }
        }
        const rawHeaders = {};
        for (const [k, v] of r.headers) (rawHeaders[k.toLowerCase()] ??= []).push(v);
        return { url: String(url), status: r.status, ok: r.status >= 200 && r.status < 300, headers: Object.fromEntries(Object.entries(rawHeaders).map(([k, v]) => [k, v[0]])), rawHeaders, data };
    }
    class Headers { constructor(list) { this.list = list; } get(k) { const all = this.list.filter(h => h[0].toLowerCase() === k.toLowerCase()); return all.length ? all.map(h => h[1]).join(', ') : null; } has(k) { return this.get(k) !== null; } forEach(f) { this.list.forEach(([k, v]) => f(v, k.toLowerCase())); } entries() { return this.list.map(([k, v]) => [k.toLowerCase(), v]).values(); } [Symbol.iterator]() { return this.entries(); } }
    define('fetch', async (url, o = {}) => {
        const r = send(url, o, true);
        const data = fromBase64(r.body);
        const text = async () => new TextDecoder().decode(data);
        const once = async function* () { yield data; };
        return {
            url: String(url), status: r.status, statusText: '', ok: r.status >= 200 && r.status < 300, headers: new Headers(r.headers),
            text, json: async () => JSON.parse(await text()), arrayBuffer: async () => data.buffer, blob: async () => new Blob([data]),
            body: { getReader() { let done = false; return { async read() { const v = { done, value: done ? undefined : data }; done = true; return v; }, releaseLock() {}, async cancel() {} }; }, [Symbol.asyncIterator]: once },
        };
    });
    const http = {
        fetch: tauriFetch, Body, ResponseType,
        getClient: async () => ({
            request: o => tauriFetch(o.url, o), get: (u, o) => tauriFetch(u, { ...o, method: 'GET' }), post: (u, body, o) => tauriFetch(u, { ...o, method: 'POST', body }),
            put: (u, body, o) => tauriFetch(u, { ...o, method: 'PUT', body }), delete: (u, o) => tauriFetch(u, { ...o, method: 'DELETE' }), drop: async () => {},
        }),
    };
    // The collection template uses these names without importing them.
    define('Body', Body);
    define('ResponseType', ResponseType);

    // ---- files, databases, helper programs
    const BaseDirectory = { AppCache: 16, AppConfig: 13 };
    const place = (path, o) => ({ path: String(path), dir: o?.dir ? 'cache' : '' });
    class Database {
        constructor(path) { this.path = path; }
        static async load(path) { return new Database(path); }
        static get(path) { return new Database(path); }
        async select(sql, args = []) { return call('sql', { path: this.path, sql, args }); }
        async execute(sql, args = []) { const rows = call('sql', { path: this.path, sql, args }); return { rowsAffected: rows.length, lastInsertId: 0 }; }
        async close() { return true; }
    }
    const env = call('env');
    let cryptoJs;
    const utils = {
        tauriFetch, http, Database, BaseDirectory, cacheDir: env.cacheDir, pluginDir: env.pluginDir, osType: env.osType,
        readTextFile: async (p, o) => call('readText', place(p, o)),
        readBinaryFile: async (p, o) => fromBase64(call('readBinary', place(p, o))),
        run: async (cmd, args = []) => call('run', { cmd: String(cmd), args: args.map(String) }),
        // Sixty kilobytes of script, parsed only when a plugin really signs something.
        get CryptoJS() { return cryptoJs ??= (0, eval)(call('cryptoJs') + ';CryptoJS'); },
    };

    // ---- dictionary results become text, laid out like the built-in dictionaries
    const plain = s => String(s ?? '').replace(/<br\s*\/?>/gi, '\n').replace(/<[^>]+>/g, '').trim();
    const layout = r => {
        if (typeof r === 'string') return r.trim();
        if (r === undefined || r === null) return '';
        if (typeof r !== 'object') return String(r);
        const out = [];
        const sounds = (r.pronunciations ?? []).filter(p => p.symbol).map(p => [p.region, p.symbol].filter(Boolean).join(' '));
        if (sounds.length) out.push(sounds.join('   '));
        for (const e of r.explanations ?? []) if (e.explains?.length) out.push([e.trait, e.explains.map(plain).join('; ')].filter(Boolean).join(' '));
        const more = (r.associations ?? []).map(plain).filter(Boolean);
        if (more.length) out.push(more.join('; '));
        for (const s of r.sentence ?? []) out.push([s.source, s.target].filter(Boolean).map(plain).join('\n'));
        return out.length ? out.join('\n') : JSON.stringify(r, null, 2);
    };

    globalThis.__run = (script, kind, args, config) => {
        const options = { config, utils, detect: env.detected, setResult: v => call('partial', layout(v)) };
        const fail = e => call('done', { error: e instanceof Error ? e.message : typeof e === 'string' ? e : JSON.stringify(e) });
        try {
            const entry = (0, eval)(`${script}\n;${kind}`);
            Promise.resolve(entry(...args, options)).then(v => call('done', { text: layout(v) })).catch(fail);
        } catch (e) { fail(e); }
    };
})();
