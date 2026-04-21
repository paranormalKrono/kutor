import { Routes } from '@angular/router';

export const appRoutes: Routes = [
  { path: '', redirectTo: 'feed', pathMatch: 'full' },
  {
    path: 'feed',
    loadComponent: () => import('./features/feed/feed.component').then(m => m.FeedComponent)
  },
  {
    path: 'events/:id',
    loadComponent: () => import('./features/event-detail/event-detail.component').then(m => m.EventDetailComponent)
  },
  { path: '**', redirectTo: 'feed' }
];