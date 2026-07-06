import Hls from 'hls.js';

export type PlayerState = 'idle' | 'loading' | 'playing' | 'error';

export interface PlayerEvents {
  onState: (state: PlayerState, detail?: string) => void;
}

export class Player {
  private hls: Hls | null = null;
  private readonly video: HTMLVideoElement;
  private readonly events: PlayerEvents;

  constructor(video: HTMLVideoElement, events: PlayerEvents) {
    this.video = video;
    this.events = events;

    video.addEventListener('playing', () => this.events.onState('playing'));
    video.addEventListener('waiting', () => this.events.onState('loading'));
    video.addEventListener('error', () => {
      const err = this.video.error;
      this.events.onState('error', err ? `MediaError ${err.code}` : 'unknown media error');
    });
  }

  async play(m3u8Url: string): Promise<void> {
    this.stop();
    this.events.onState('loading');

    // Safari: native HLS
    if (this.video.canPlayType('application/vnd.apple.mpegurl')) {
      this.video.src = m3u8Url;
      await this.tryPlay();
      return;
    }

    // Chrome/Firefox/Edge: MSE via hls.js
    if (!Hls.isSupported()) {
      this.events.onState('error', 'browser supports neither native HLS nor MSE');
      return;
    }

    this.hls = new Hls({
      // Low-latency for live TV but tolerant of Broadway rebuffers.
      liveDurationInfinity: true,
      lowLatencyMode: false,
      backBufferLength: 30,
    });

    this.hls.on(Hls.Events.ERROR, (_ev, data) => {
      if (!data.fatal) return;
      const detail = `${data.type}/${data.details}`;
      switch (data.type) {
        case Hls.ErrorTypes.NETWORK_ERROR:
          this.hls?.startLoad();
          this.events.onState('loading', `network retry (${detail})`);
          break;
        case Hls.ErrorTypes.MEDIA_ERROR:
          this.hls?.recoverMediaError();
          this.events.onState('loading', `media recover (${detail})`);
          break;
        default:
          this.events.onState('error', detail);
          this.stop();
      }
    });

    this.hls.loadSource(m3u8Url);
    this.hls.attachMedia(this.video);
    await this.tryPlay();
  }

  private async tryPlay(): Promise<void> {
    try {
      await this.video.play();
    } catch (e) {
      // Autoplay blocks are not an error — the user needs to click.
      this.events.onState('idle', `autoplay blocked: ${(e as Error).message}`);
    }
  }

  stop(): void {
    if (this.hls) {
      this.hls.destroy();
      this.hls = null;
    }
    this.video.pause();
    this.video.removeAttribute('src');
    this.video.load();
  }
}