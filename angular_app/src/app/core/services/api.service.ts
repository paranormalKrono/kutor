import { inject, Injectable } from '@angular/core';
import { HttpClient, HttpParams } from '@angular/common/http';
import { Observable } from 'rxjs';
import { environment } from '../../environments/environment';

export interface EventFeedItem {
  event_id: number;
  title: string;
  start_at: string;
  venue_name: string;
  cover_cdn_url: string;
}

@Injectable({ providedIn: 'root' })
export class ApiService {
  private http = inject(HttpClient);
  private base = environment.apiUrl;

  getFeed(page: number, limit: number): Observable<EventFeedItem[]> {
    const params = new HttpParams().set('page', page).set('limit', limit);
    return this.http.get<EventFeedItem[]>(`${this.base}/feed`, { params });
  }

  getEventDetails(id: number): Observable<any> {
    return this.http.get(`${this.base}/events/${id}/details`);
  }

  logInteraction(eventId: number, action: string, rating?: number): void {
    this.http.post(`${this.base}/events/${eventId}/log`, { action, rating })
      .subscribe();
  }
}