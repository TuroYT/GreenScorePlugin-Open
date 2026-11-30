import { env } from '$env/dynamic/private';
export const BACKEND_URL = env.PUBLIC_API_URL ?? env.BACKEND_URL ?? 'http://localhost:3000';
export const ELECTRICITY_MAP_API_KEY = env.ELECTRICITY_MAPS_API_KEY ?? env.ELECTRICITY_MAP_API_KEY ?? '';
