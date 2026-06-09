import { Component, inject, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ApiService, EventFeedItem } from '../../core/services/api.service';

@Component({
  selector: 'app-feed',
  standalone: true,
  imports: [CommonModule],
  template: `
    <section class="feed">
      @if (loading()) { <div class="skeleton">Загрузка...</div> }
      @else if (error()) { <div class="error">{{ error() }}</div> }
      @else {
        @for (item of items(); track item.event_id) {
          <article class="card">
            <img [src]="item.cover_cdn_url" loading="lazy" />
            <h3>{{ item.title }}</h3>
            <p>{{ item.start_at | date:'medium' }}</p>
            <p>{{ item.venue_name }}</p>
          </article>
        }
      }
    </section>
  `,
  styles: [`
    .feed { display: grid; gap: 16px; max-width: 800px; margin: 0 auto; padding: 20px; }
    .card { border-radius: 12px; overflow: hidden; box-shadow: 0 2px 8px rgba(0,0,0,0.1); }
    .card img { width: 100%; aspect-ratio: 16/9; object-fit: cover; }
    .card h3, .card p { padding: 8px 12px; margin: 0; }
    .skeleton, .error { text-align: center; padding: 40px; }
    .error { color: #d32f2f; }
  `]
})
export class FeedComponent implements OnInit {
  private api = inject(ApiService);

  loading = signal(true);
  error = signal<string | null>(null);
  items = signal<EventFeedItem[]>([]);

  ngOnInit() {
    this.api.getFeed(1, 20).subscribe({
      next: (data) => { this.items.set(data); this.loading.set(false); },
      error: (err) => { this.error.set(err.message); this.loading.set(false); }
    });
  }
}