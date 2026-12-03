import { request as httpRequest, Agent as HttpAgent } from 'node:http';
import { request as httpsRequest, Agent as HttpsAgent } from 'node:https';

const [address, sampleCount = '120', workers = '1', runCount = '3'] = process.argv.slice(2);
if (!address) {
    throw new Error('Usage: node docs/benchmark-http.mjs URL [requests] [concurrency] [runs]');
}
const url = new URL(address);
const [count, concurrency, runs] = [sampleCount, workers, runCount].map(Number);
if (![count, concurrency, runs].every(value => Number.isSafeInteger(value) && value > 0) || concurrency > count) {
    throw new Error('Requests, concurrency, and runs must be positive integers. Concurrency cannot exceed requests.');
}
const https = url.protocol === 'https:';
if (!https && url.protocol !== 'http:') throw new Error('Use an HTTP or HTTPS URL.');
const send = https ? httpsRequest : httpRequest;
const Agent = https ? HttpsAgent : HttpAgent;
const percentile = (sorted, p) => sorted[Math.ceil(sorted.length * p) - 1] ?? null;
const token = process.env.BENCH_TOKEN;
const keepSessions = process.env.BENCH_SESSION_COOKIES !== '0' && !token;

function get(agent, cookies) {
    return new Promise(resolve => {
        const started = performance.now();
        const headers = { 'Accept-Encoding': 'identity', 'Accept-Language': 'en' };
        if (cookies.size) headers.Cookie = [...cookies.values()].join('; ');
        if (token) {
            headers.Accept = 'application/json';
            headers.Authorization = `Bearer ${token}`;
        }
        const req = send(url, { agent, headers, timeout: 15_000 }, res => {
            let bytes = 0;
            res.on('data', chunk => { bytes += chunk.length; });
            res.on('end', () => {
                if (keepSessions) {
                    for (const cookie of res.headers['set-cookie'] ?? []) {
                        const pair = cookie.split(';', 1)[0];
                        cookies.set(pair.split('=', 1)[0], pair);
                    }
                }
                resolve({ status: res.statusCode, ms: performance.now() - started, bytes });
            });
            res.on('error', () => resolve({ status: 0 }));
        });
        req.on('timeout', () => req.destroy(new Error('request timed out')));
        req.on('error', () => resolve({ status: 0 }));
        req.end();
    });
}

for (let run = 1; run <= runs; run++) {
    const agent = new Agent({ keepAlive: true, maxSockets: concurrency });
    try {
        const users = Array.from({ length: concurrency }, () => new Map());
        for (const cookies of users) await get(agent, cookies);
        let remaining = count;
        const samples = [];
        const started = performance.now();
        await Promise.all(users.map(async cookies => {
            while (remaining-- > 0) samples.push(await get(agent, cookies));
        }));
        const seconds = (performance.now() - started) / 1_000;
        const successes = samples.filter(sample => sample.status === 200);
        const times = successes.map(sample => sample.ms).sort((a, b) => a - b);
        const bytes = successes.map(sample => sample.bytes).sort((a, b) => a - b);
        const statuses = {};
        for (const { status } of samples) statuses[status] = (statuses[status] ?? 0) + 1;
        console.log(JSON.stringify({
            run, count, concurrency, statuses, errors: count - successes.length,
            rps: successes.length / seconds, p50Ms: percentile(times, .50),
            p95Ms: percentile(times, .95), p99Ms: percentile(times, .99),
            medianBytes: percentile(bytes, .50),
        }));
    } finally {
        agent.destroy();
    }
}
