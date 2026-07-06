// Data types for the Broadway /TVC/ REST API.
// Field names follow the original backend (PascalCase),
// extracted from firmware/extracted/rootfs/var/www/TVC/ui/ui-1.0.0.min.js.

export interface ChannelList {
  Id: number;
  DisplayName: string;
  IsDefault?: boolean;
  Type?: number;
}

export interface Channel {
  Id: number;
  DisplayName: string;
  Major?: number;
  Minor?: number;
  ChannelNumber?: number;
  IsHD?: boolean;
  IsScrambled?: boolean;
  IsRadio?: boolean;
}

export interface EpgEntry {
  Id?: number;
  ChannelId: number;
  Title: string;
  Description?: string;
  StartTime: string;
  EndTime: string;
  Category?: string;
}

export type StreamProfile = 'm3u8' | 'm2ts' | 'mp4' | 'flv' | 'ogv';