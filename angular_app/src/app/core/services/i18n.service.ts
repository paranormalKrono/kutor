import { Injectable } from '@angular/core';
import { environment } from '../../environments/environment';

@Injectable({ providedIn: 'root' })
export class I18nService {
  currentLang = environment.defaultLang;

  setLanguage(lang: string): void {
    this.currentLang = lang;
  }
}