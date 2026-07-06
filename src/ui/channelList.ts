import type { Channel } from '../types';
import { logoUrl } from '../api';

export interface ChannelListEvents {
  onSelect: (channel: Channel) => void;
}

export class ChannelListView {
  private readonly root: HTMLUListElement;
  private readonly filterInput: HTMLInputElement;
  private readonly events: ChannelListEvents;
  private channels: Channel[] = [];
  private selectedId: number | null = null;

  constructor(root: HTMLUListElement, filterInput: HTMLInputElement, events: ChannelListEvents) {
    this.root = root;
    this.filterInput = filterInput;
    this.events = events;
    this.filterInput.addEventListener('input', () => this.render());
    this.root.addEventListener('click', (e) => this.onClick(e));
  }

  setChannels(channels: Channel[]): void {
    this.channels = channels;
    this.render();
  }

  select(channelId: number): void {
    this.selectedId = channelId;
    this.root.querySelectorAll<HTMLLIElement>('.channel').forEach((li) => {
      const active = Number(li.dataset.id) === channelId;
      li.setAttribute('aria-selected', active ? 'true' : 'false');
    });
  }

  private render(): void {
    const filter = this.filterInput.value.trim().toLowerCase();
    const items = filter
      ? this.channels.filter((c) => c.DisplayName.toLowerCase().includes(filter))
      : this.channels;

    this.root.replaceChildren(
      ...items.map((c, idx) => {
        const li = document.createElement('li');
        li.className = 'channel';
        li.setAttribute('role', 'option');
        li.dataset.id = String(c.Id);
        li.setAttribute('aria-selected', c.Id === this.selectedId ? 'true' : 'false');

        const no = document.createElement('span');
        no.className = 'channel__no';
        no.textContent = String(c.ChannelNumber ?? c.Major ?? idx + 1);

        const name = document.createElement('span');
        name.className = 'channel__name';
        name.textContent = c.DisplayName;

        const logo = document.createElement('img');
        logo.className = 'channel__logo';
        logo.alt = '';
        logo.loading = 'lazy';
        logo.src = logoUrl(c.Id);
        logo.onerror = () => {
          logo.remove();
        };

        li.append(no, name, logo);
        return li;
      }),
    );
  }

  private onClick(e: MouseEvent): void {
    const li = (e.target as HTMLElement).closest<HTMLLIElement>('.channel');
    if (!li || !li.dataset.id) return;
    const id = Number(li.dataset.id);
    const channel = this.channels.find((c) => c.Id === id);
    if (channel) {
      this.select(id);
      this.events.onSelect(channel);
    }
  }
}