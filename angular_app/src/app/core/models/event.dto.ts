export interface EventFeedItem {
  event_id: number;
  title: string;
  start_at: string;
  venue_name: string;
  cover_cdn_url: string;
  channel_title: string;
  score?: number;
}

export interface EventDetails {
  event_id: number;
  title: string;
  description: string;
  start_at: string;
  venue: { name: string; lat: number; lon: number };
  media: { cdn_url: string; type: 'image' | 'video' }[];
  comments_count: number;
}