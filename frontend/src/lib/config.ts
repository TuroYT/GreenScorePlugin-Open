import { env } from '$env/dynamic/private';
import { env as publicEnv } from '$env/dynamic/public';
export const BACKEND_URL = publicEnv.PUBLIC_API_URL ?? env.BACKEND_URL ?? 'http://localhost:3000';
export const ELECTRICITY_MAP_API_KEY = env.ELECTRICITY_MAPS_API_KEY ?? env.ELECTRICITY_MAP_API_KEY ?? '';
