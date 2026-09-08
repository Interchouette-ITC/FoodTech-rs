import { Component, inject } from '@angular/core';

import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'ft-about-page',
  template: `
    <div class="row">
      <div class="col-lg-10 mx-auto">
        <h1>{{ i18n.t('aboutTitle') }}</h1>
        <div class="card mb-4">
          <div class="card-body">
            <div class="row align-items-center">
              <div class="col-md-6">
                <h3>{{ i18n.t('aboutHeadline') }}</h3>
                <p class="lead">{{ i18n.t('aboutLead') }}</p>
                <p>{{ i18n.t('aboutBody') }}</p>
              </div>
              <div class="col-md-6 text-center">
                <div class="bg-light rounded p-5">
                  <i class="bi bi-gear-fill display-1 text-primary"></i>
                </div>
              </div>
            </div>
          </div>
        </div>
        <div class="row">
          <div class="col-md-4 mb-4">
            <div class="card h-100 text-center">
              <div class="card-body">
                <i class="bi bi-shield-check display-4 text-success mb-3"></i>
                <h5>{{ i18n.t('aboutQuality') }}</h5>
                <p>{{ i18n.t('aboutQualityBody') }}</p>
              </div>
            </div>
          </div>
          <div class="col-md-4 mb-4">
            <div class="card h-100 text-center">
              <div class="card-body">
                <i class="bi bi-headset display-4 text-primary mb-3"></i>
                <h5>{{ i18n.t('aboutSupport') }}</h5>
                <p>{{ i18n.t('aboutSupportBody') }}</p>
              </div>
            </div>
          </div>
          <div class="col-md-4 mb-4">
            <div class="card h-100 text-center">
              <div class="card-body">
                <i class="bi bi-truck display-4 text-warning mb-3"></i>
                <h5>{{ i18n.t('aboutDelivery') }}</h5>
                <p>{{ i18n.t('aboutDeliveryBody') }}</p>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  `,
})
export class AboutPage {
  readonly i18n = inject(LocaleStore);
}
