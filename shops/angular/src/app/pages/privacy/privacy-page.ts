import { Component, inject } from '@angular/core';

import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-privacy-page',
  template: `
    <div class="row">
      <div class="col-lg-8 mx-auto">
        <h1>{{ i18n.t('privacyTitle') }}</h1>
        <div class="card">
          <div class="card-body">
            <p>{{ i18n.t('privacyBody') }}</p>
          </div>
        </div>
      </div>
    </div>
  `,
})
export class PrivacyPage {
  readonly i18n = inject(LocaleStore);
}
