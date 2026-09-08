import { TestBed } from '@angular/core/testing';

import { LocaleStore } from './locale.store';

describe('LocaleStore', () => {
  beforeEach(() => {
    localStorage.clear();
    TestBed.configureTestingModule({});
  });

  it('defaults to Russian', () => {
    const store = TestBed.inject(LocaleStore);
    expect(store.locale()).toBe('ru');
    expect(store.t('brand')).toContain('FoodTech');
  });

  it('switches to French and persists', () => {
    const store = TestBed.inject(LocaleStore);
    store.setLocale('fr');
    expect(store.locale()).toBe('fr');
    expect(localStorage.getItem('foodtech.locale')).toBe('fr');
    expect(store.t('navIndustries')).toBe('Industries');
  });

  it('interpolates signed-in message', () => {
    const store = TestBed.inject(LocaleStore);
    const text = store.t('signedInAs', { email: 'a@b.c', roles: 'Admin' });
    expect(text).toContain('a@b.c');
    expect(text).toContain('Admin');
  });
});
