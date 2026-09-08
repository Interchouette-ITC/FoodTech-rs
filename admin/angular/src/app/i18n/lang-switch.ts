import { Component, inject } from '@angular/core';

import { Locale, LocaleStore } from './locale.store';

@Component({
  selector: 'ft-lang-switch',
  template: `
    <div class="ft-lang-switch" role="group" [attr.aria-label]="locale.t('langSwitch')">
      <button type="button" [class.active]="locale.isRu()" (click)="set('ru')" title="Русский">
        🇷🇺
      </button>
      <button type="button" [class.active]="locale.isFr()" (click)="set('fr')" title="Français">
        🇫🇷
      </button>
    </div>
  `,
})
export class LangSwitch {
  readonly locale = inject(LocaleStore);

  set(next: Locale): void {
    this.locale.setLocale(next);
  }
}
