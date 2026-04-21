import { Component, inject, input, OnInit, signal } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ActivatedRoute } from '@angular/router';
import { ApiService } from '../../core/services/api.service';

@Component({
  selector: 'app-event-detail',
  standalone: true,
  imports: [CommonModule],
  template: `
    <article class="event-detail">
      @if (loading()) {
        <div class="skeleton">Загрузка...</div>
      } @else if (error()) {
        <div class="error">{{ error() }}</div>
      } @else if (event()) {
        <img [src]="event()!.cover" [alt]="event()!.title" />
        <h1>{{ event()!.title }}</h1>
        <time>{{ event()!.start_at | date:'full' }}</time>
        <p>{{ event()!.description }}</p>
        <button (click)="onBack()">← Назад</button>
      }
    </article>
  `,
  styles: [`
    .event-detail { max-width: 800px; margin: 0 auto; padding: 20px; }
    img { width: 100%; border-radius: 12px; margin-bottom: 20px; }
    h1 { margin: 0 0 12px; }
    time { color: #666; display: block; margin-bottom: 16px; }
    button { padding: 8px 16px; cursor: pointer; }
    .error { color: #d32f2f; text-align: center; }
  `]
})
export class EventDetailComponent implements OnInit {
  private api = inject(ApiService);
  private route = inject(ActivatedRoute);
  
  loading = signal(true);
  error = signal<string | null>(null);
  event = signal<any>(null);

  ngOnInit() {
    const id = this.route.snapshot.paramMap.get('id');
    if (id) {
      this.api.getEventDetails(+id).subscribe({
        next: (data) => {
          this.event.set(data);
          this.loading.set(false);
        },
        error: (err) => {
          this.error.set(err.message);
          this.loading.set(false);
        }
      });
    }
  }

  onBack() {
    window.history.back();
  }
}