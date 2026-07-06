import type { Channel, ChannelList, EpgEntry, StreamProfile } from './types';

// All requests are relative to / — the Broadway serves the UI itself.
// In dev mode Vite proxies /TVC/* to BROADWAY_HOST.
const BASE = '';

async function getJson<T>(path: string): Promise<T> {
  const res = await fetch(`${BASE}${path}`, {
    credentials: 'same-origin',
    headers: { Accept: 'application/json' },
  });
  if (!res.ok) {
    throw new Error(`GET ${path} → ${res.status} ${res.statusText}`);
  }
  return (await res.json()) as T;
}

export async function listChannelLists(): Promise<ChannelList[]> {
  return getJson<ChannelList[]>('/TVC/user/data/tv/channellists');
}

export async function listChannels(listId: number): Promise<Channel[]> {
  const data = await getJson<ChannelList & { Channels?: Channel[] }>(
    `/TVC/user/data/tv/channellists/${listId}`,
  );
  return data.Channels ?? [];
}

export async function currentEpg(channelId: number): Promise<EpgEntry | null> {
  try {
    return await getJson<EpgEntry>(`/TVC/user/data/epg/current/${channelId}`);
  } catch {
    return null;
  }
}

// The Broadway expects the service reference (channel.Id) as a query parameter.
// The exact name varied between firmware revisions between `service`, `channel`
// and `id` — the player tries them in order.
export function streamUrl(channelId: number, profile: StreamProfile = 'm3u8'): string {
  const params = new URLSearchParams({ id: String(channelId) });
  return `${BASE}/TVC/user/data/profiles/${profile}?${params.toString()}`;
}

export function logoUrl(channelId: number): string {
  const params = new URLSearchParams({
    type: '1',
    id: String(channelId),
    default: 'emptyChannelLogo',
  });
  return `${BASE}/TVC/Resource?${params.toString()}`;
}