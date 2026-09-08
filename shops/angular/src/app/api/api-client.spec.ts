import { TestBed } from '@angular/core/testing';
import { provideHttpClient } from '@angular/common/http';

import { ApiClient } from './api-client';

describe('ApiClient', () => {
  let client: ApiClient;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), ApiClient],
    });
    client = TestBed.inject(ApiClient);
  });

  it('builds URLs from the API base', () => {
    expect(client.url('/v1/equipment')).toBe('/api/v1/equipment');
  });

  it('strips a trailing slash on the base', () => {
    expect(client.url('/v1/lookups')).toBe('/api/v1/lookups');
  });
});
