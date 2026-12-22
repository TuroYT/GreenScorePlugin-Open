import {BACKEND_URL} from "$lib/config.ts";
import type {RequestHandler} from './$types';


export const fallback: RequestHandler = async ({ params, request }) => {
    const route = params.path;
    const backendUrl = `${BACKEND_URL}/plugin/${route}`;

    // `duplex` est nécessaire à partir de Node 18 mais manque dans RequestInit.
    const options: RequestInit & { duplex?: 'half' } = {
        method: request.method,
        headers: new Headers(request.headers),
    };


    if (request.method !== 'GET' && request.method !== 'HEAD') {
        options.body = await request.arrayBuffer();
        options.duplex = 'half';
    }

    try {
        return await fetch(backendUrl, options);
    } catch (err) {
        console.error('Erreur Proxy Rust:', err);
        return new Response('errors.backend_communication', { status: 502 });
    }
};