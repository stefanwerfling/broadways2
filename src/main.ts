import { currentEpg, listChannelLists, listChannels, streamUrl } from './api';
import { Player, type PlayerState } from './player';
import { ChannelListView } from './ui/channelList';
import type { Channel, ChannelList } from './types';

const $ = <T extends HTMLElement>(id: string): T => {
  const el = document.getElementById(id);
  if (!el) throw new Error(`#${id} not in DOM`);
  return el as T;
};

const app = $('app');
const video = $<HTMLVideoElement>('video');
const listSelect = $<HTMLSelectElement>('channelListSelect');
const filter = $<HTMLInputElement>('channelFilter');
const listUl = $<HTMLUListElement>('channelList');
const nowChannel = $('nowChannel');
const nowShow = $('nowShow');
const diag = $('diag');
const overlay = $<HTMLElement>('playerOverlay');

function setState(state: PlayerState, detail?: string): void {
  app.dataset.state = state;
  if (detail) {
    diag.textContent = detail;
  } else if (state === 'playing') {
    diag.textContent = '';
  }
  if (state === 'error') {
    overlay.querySelector('.player__hint')!.textContent = `Error: ${detail ?? 'unknown'}`;
  }
}

const player = new Player(video, { onState: setState });

const channelView = new ChannelListView(listUl, filter, {
  onSelect: async (channel) => {
    nowChannel.textContent = channel.DisplayName;
    nowShow.textContent = '';
    await player.play(streamUrl(channel.Id));

    const epg = await currentEpg(channel.Id);
    if (epg) {
      nowShow.textContent = epg.Title;
    }
  },
});

async function loadChannelList(id: number): Promise<void> {
  const channels = await listChannels(id);
  channelView.setChannels(channels);
}

async function boot(): Promise<void> {
  try {
    const lists: ChannelList[] = await listChannelLists();
    if (lists.length === 0) {
      setState('error', 'no channel lists found');
      return;
    }

    listSelect.replaceChildren(
      ...lists.map((l) => {
        const opt = document.createElement('option');
        opt.value = String(l.Id);
        opt.textContent = l.DisplayName;
        return opt;
      }),
    );
    listSelect.addEventListener('change', () => {
      void loadChannelList(Number(listSelect.value));
    });

    const initial = lists.find((l) => l.IsDefault) ?? lists[0]!;
    listSelect.value = String(initial.Id);
    await loadChannelList(initial.Id);
    setState('idle');
  } catch (e) {
    setState('error', (e as Error).message);
  }
}

// Best-effort: don't fight the user if a channel is already playing.
void boot();

// For diagnostics from the browser console:
Object.assign(window as unknown as Record<string, unknown>, {
  __broadway: { player, loadChannelList, currentChannel: null as Channel | null },
});