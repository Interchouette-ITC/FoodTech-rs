import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';

import { FoodtechApi } from '../../api/foodtech.api';
import { EquipmentDetail, EquipmentWriteBody, Lookups } from '../../api/models';
import { AuthStore } from '../../core/auth.store';
import { LocaleStore } from '../../i18n/locale.store';

interface SpecDraft {
  spec_key: string;
  spec_value: string;
  unit: string;
}

@Component({
  selector: 'ft-equipment-edit-page',
  imports: [FormsModule, RouterLink],
  template: `
    <a routerLink="/my-equipment" class="text-muted small d-inline-block mb-3">{{
      i18n.t('equipmentBackList')
    }}</a>
    <h1 class="h3 mb-3">
      {{ editingId() === null ? i18n.t('equipmentCreateTitle') : i18n.t('equipmentEditTitle') }}
    </h1>

    @if (error()) {
      <p class="text-danger">{{ error() }}</p>
    }

    <form class="row g-3" (ngSubmit)="save()">
      <div class="col-lg-6">
        <label class="form-label" for="eq-name">{{ i18n.t('equipmentName') }}</label>
        <input id="eq-name" class="form-control" [(ngModel)]="name" name="name" required />
      </div>
      <div class="col-lg-6">
        <label class="form-label" for="eq-model">{{ i18n.t('equipmentModel') }}</label>
        <input id="eq-model" class="form-control" [(ngModel)]="model" name="model" />
      </div>
      <div class="col-md-4">
        <label class="form-label" for="eq-industry">{{ i18n.t('equipmentIndustry') }}</label>
        <select
          id="eq-industry"
          class="form-select"
          [(ngModel)]="industryId"
          name="industry"
          required
        >
          <option [ngValue]="0">{{ i18n.t('equipmentSelect') }}</option>
          @for (item of lookups()?.industries ?? []; track item.id) {
            <option [ngValue]="item.id">{{ item.name }}</option>
          }
        </select>
      </div>
      <div class="col-md-4">
        <label class="form-label" for="eq-category">{{ i18n.t('equipmentCategory') }}</label>
        <select
          id="eq-category"
          class="form-select"
          [(ngModel)]="categoryId"
          name="category"
          required
        >
          <option [ngValue]="0">{{ i18n.t('equipmentSelect') }}</option>
          @for (item of lookups()?.equipment_categories ?? []; track item.id) {
            <option [ngValue]="item.id">{{ item.name }}</option>
          }
        </select>
      </div>
      <div class="col-md-4">
        <label class="form-label" for="eq-mfg">{{ i18n.t('equipmentManufacturer') }}</label>
        <select id="eq-mfg" class="form-select" [(ngModel)]="manufacturerId" name="mfg">
          <option [ngValue]="null">{{ i18n.t('equipmentManufacturerNone') }}</option>
          @for (item of lookups()?.manufacturers ?? []; track item.id) {
            <option [ngValue]="item.id">{{ item.name }}</option>
          }
        </select>
        <div class="form-text">
          @if (auth.me()?.manufacturer_id) {
            <a routerLink="/manufacturer">{{ i18n.t('mfrEditLink') }}</a>
          } @else {
            <a routerLink="/manufacturer">{{ i18n.t('mfrCreateLink') }}</a>
          }
        </div>
      </div>
      <div class="col-lg-6">
        <label class="form-label" for="eq-short">{{ i18n.t('equipmentShortDescription') }}</label>
        <textarea
          id="eq-short"
          class="form-control"
          rows="3"
          [(ngModel)]="shortDescription"
          name="short"
        ></textarea>
      </div>
      <div class="col-lg-6">
        <label class="form-label" for="eq-desc">{{ i18n.t('equipmentDescription') }}</label>
        <textarea
          id="eq-desc"
          class="form-control"
          rows="3"
          [(ngModel)]="description"
          name="desc"
        ></textarea>
      </div>
      <div class="col-12">
        <div class="form-check">
          <input
            id="eq-pub"
            class="form-check-input"
            type="checkbox"
            [(ngModel)]="isPublished"
            name="published"
          />
          <label class="form-check-label" for="eq-pub">{{ i18n.t('equipmentPublished') }}</label>
        </div>
      </div>

      <div class="col-12">
        <h2 class="h5">{{ i18n.t('equipmentSpecs') }}</h2>
        @for (spec of specs; track $index) {
          <div class="row g-2 mb-2 align-items-end">
            <div class="col-md-4">
              <label class="form-label" [attr.for]="'sk-' + $index">{{
                i18n.t('equipmentSpecKey')
              }}</label>
              <input
                class="form-control"
                [id]="'sk-' + $index"
                [(ngModel)]="spec.spec_key"
                [name]="'sk-' + $index"
              />
            </div>
            <div class="col-md-4">
              <label class="form-label" [attr.for]="'sv-' + $index">{{
                i18n.t('equipmentSpecValue')
              }}</label>
              <input
                class="form-control"
                [id]="'sv-' + $index"
                [(ngModel)]="spec.spec_value"
                [name]="'sv-' + $index"
              />
            </div>
            <div class="col-md-3">
              <label class="form-label" [attr.for]="'su-' + $index">{{
                i18n.t('equipmentSpecUnit')
              }}</label>
              <input
                class="form-control"
                [id]="'su-' + $index"
                [(ngModel)]="spec.unit"
                [name]="'su-' + $index"
              />
            </div>
            <div class="col-md-1">
              <button
                type="button"
                class="btn btn-outline-danger w-100"
                (click)="removeSpec($index)"
              >
                <i class="bi bi-x"></i>
              </button>
            </div>
          </div>
        }
        <button type="button" class="btn btn-sm btn-outline-secondary" (click)="addSpec()">
          {{ i18n.t('equipmentAddSpec') }}
        </button>
      </div>

      @if (editingId() !== null) {
        <div class="col-12">
          <h2 class="h5">{{ i18n.t('equipmentImages') }}</h2>
          <div class="row g-2 mb-3">
            @for (image of images(); track image.id) {
              <div class="col-6 col-md-3">
                <div class="border rounded p-2">
                  <img [src]="image.url" [alt]="image.alt_text || name" class="img-fluid mb-1" />
                  @if (image.is_primary) {
                    <div class="small text-success">{{ i18n.t('equipmentPrimary') }}</div>
                  }
                  <button
                    type="button"
                    class="btn btn-sm btn-outline-danger w-100"
                    (click)="removeImage(image.id)"
                  >
                    <i class="bi bi-trash"></i>
                  </button>
                </div>
              </div>
            }
          </div>
          <div class="row g-2 align-items-end mb-3">
            <div class="col-md-8">
              <label class="form-label" for="img-file">{{ i18n.t('equipmentUploadFile') }}</label>
              <input
                id="img-file"
                class="form-control"
                type="file"
                accept="image/jpeg,image/png,image/webp,image/gif"
                (change)="onFileSelected($event)"
              />
            </div>
            <div class="col-md-4">
              <div class="form-check mb-2">
                <input
                  id="img-primary"
                  class="form-check-input"
                  type="checkbox"
                  [(ngModel)]="uploadAsPrimary"
                  name="uploadPrimary"
                />
                <label class="form-check-label" for="img-primary">{{
                  i18n.t('equipmentPrimary')
                }}</label>
              </div>
              <button
                type="button"
                class="btn btn-outline-primary w-100"
                (click)="uploadFile()"
                [disabled]="!selectedFile"
              >
                {{ i18n.t('equipmentUpload') }}
              </button>
            </div>
          </div>
          <div class="row g-2 align-items-end">
            <div class="col-md-6">
              <label class="form-label" for="img-url">{{ i18n.t('equipmentImageUrl') }}</label>
              <input id="img-url" class="form-control" [(ngModel)]="newImageUrl" name="imgUrl" />
            </div>
            <div class="col-md-4">
              <label class="form-label" for="img-alt">{{ i18n.t('equipmentImageAlt') }}</label>
              <input id="img-alt" class="form-control" [(ngModel)]="newImageAlt" name="imgAlt" />
            </div>
            <div class="col-md-2">
              <button type="button" class="btn btn-outline-primary w-100" (click)="addImage()">
                {{ i18n.t('equipmentAddImage') }}
              </button>
            </div>
          </div>
        </div>
      }

      <div class="col-12 d-flex gap-2">
        <button class="btn btn-primary" type="submit" [disabled]="busy()">
          {{ i18n.t('equipmentSave') }}
        </button>
        <a class="btn btn-outline-secondary" routerLink="/my-equipment">{{
          i18n.t('equipmentCancel')
        }}</a>
      </div>
    </form>
  `,
})
export class EquipmentEditPage implements OnInit {
  private readonly api = inject(FoodtechApi);
  private readonly route = inject(ActivatedRoute);
  private readonly router = inject(Router);
  readonly auth = inject(AuthStore);
  readonly i18n = inject(LocaleStore);

  readonly editingId = signal<number | null>(null);
  readonly lookups = signal<Lookups | null>(null);
  readonly images = signal<EquipmentDetail['images']>([]);
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  name = '';
  model = '';
  shortDescription = '';
  description = '';
  industryId = 0;
  categoryId = 0;
  manufacturerId: number | null = null;
  isPublished = false;
  specs: SpecDraft[] = [];
  newImageUrl = '';
  newImageAlt = '';
  selectedFile: File | null = null;
  uploadAsPrimary = false;

  ngOnInit(): void {
    this.api.lookups().subscribe({
      next: (value) => this.lookups.set(value),
      error: () => this.error.set(this.i18n.t('loadError')),
    });

    const idParam = this.route.snapshot.paramMap.get('id');
    if (idParam && idParam !== 'new') {
      const id = Number(idParam);
      this.editingId.set(id);
      this.api.getMyEquipment(id).subscribe({
        next: (detail) => this.applyDetail(detail),
        error: () => this.error.set(this.i18n.t('loadError')),
      });
    }
  }

  applyDetail(detail: EquipmentDetail): void {
    this.name = detail.name;
    this.model = detail.model ?? '';
    this.shortDescription = detail.short_description ?? '';
    this.description = detail.description ?? '';
    this.industryId = detail.industry_id;
    this.categoryId = detail.equipment_category_id;
    this.manufacturerId = detail.manufacturer_id;
    this.isPublished = detail.is_published;
    this.specs = detail.specs.map((spec) => ({
      spec_key: spec.spec_key,
      spec_value: spec.spec_value,
      unit: spec.unit ?? '',
    }));
    this.images.set(detail.images);
  }

  addSpec(): void {
    this.specs = [...this.specs, { spec_key: '', spec_value: '', unit: '' }];
  }

  removeSpec(index: number): void {
    this.specs = this.specs.filter((_, i) => i !== index);
  }

  body(): EquipmentWriteBody | null {
    if (!this.name.trim() || this.industryId === 0 || this.categoryId === 0) {
      return null;
    }
    return {
      name: this.name.trim(),
      model: this.model.trim() || undefined,
      short_description: this.shortDescription.trim() || undefined,
      description: this.description.trim() || undefined,
      industry_id: this.industryId,
      equipment_category_id: this.categoryId,
      manufacturer_id: this.manufacturerId,
      is_published: this.isPublished,
      specs: this.specs
        .filter((spec) => spec.spec_key.trim())
        .map((spec, index) => ({
          spec_key: spec.spec_key.trim(),
          spec_value: spec.spec_value,
          unit: spec.unit.trim() || undefined,
          sort_order: index,
        })),
    };
  }

  save(): void {
    const body = this.body();
    if (!body) {
      this.error.set(this.i18n.t('myEquipmentSaveFailed'));
      return;
    }
    this.busy.set(true);
    this.error.set(null);
    const id = this.editingId();
    if (id === null) {
      this.api.createMyEquipment(body).subscribe({
        next: (created) => {
          this.busy.set(false);
          void this.router.navigate(['/my-equipment', created.id, 'edit']);
        },
        error: () => {
          this.busy.set(false);
          this.error.set(this.i18n.t('myEquipmentSaveFailed'));
        },
      });
      return;
    }
    this.api.updateMyEquipment(id, body).subscribe({
      next: () => {
        this.busy.set(false);
        void this.router.navigateByUrl('/my-equipment');
      },
      error: () => {
        this.busy.set(false);
        this.error.set(this.i18n.t('myEquipmentSaveFailed'));
      },
    });
  }

  onFileSelected(event: Event): void {
    const input = event.target as HTMLInputElement;
    this.selectedFile = input.files?.[0] ?? null;
  }

  uploadFile(): void {
    const id = this.editingId();
    const file = this.selectedFile;
    if (id === null || !file) {
      return;
    }
    this.api
      .uploadMyEquipmentImage(id, file, this.uploadAsPrimary || this.images().length === 0)
      .subscribe({
        next: () => {
          this.selectedFile = null;
          this.uploadAsPrimary = false;
          this.api.getMyEquipment(id).subscribe({
            next: (detail) => this.images.set(detail.images),
          });
        },
        error: () => this.error.set(this.i18n.t('myEquipmentSaveFailed')),
      });
  }

  addImage(): void {
    const id = this.editingId();
    const url = this.newImageUrl.trim();
    if (id === null || !url) {
      return;
    }
    this.api
      .addMyEquipmentImage(id, {
        url,
        alt_text: this.newImageAlt.trim() || undefined,
        is_primary: this.images().length === 0,
      })
      .subscribe({
        next: () => {
          this.newImageUrl = '';
          this.newImageAlt = '';
          this.api.getMyEquipment(id).subscribe({
            next: (detail) => this.images.set(detail.images),
          });
        },
        error: () => this.error.set(this.i18n.t('myEquipmentSaveFailed')),
      });
  }

  removeImage(imageId: number): void {
    const id = this.editingId();
    if (id === null) {
      return;
    }
    this.api.deleteMyEquipmentImage(id, imageId).subscribe({
      next: () => {
        this.api.getMyEquipment(id).subscribe({
          next: (detail) => this.images.set(detail.images),
        });
      },
      error: () => this.error.set(this.i18n.t('myEquipmentDeleteFailed')),
    });
  }
}
