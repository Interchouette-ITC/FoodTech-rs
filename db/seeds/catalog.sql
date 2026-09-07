-- Idempotent catalog seed for FoodTech-rs (lookups + sample published listing).
-- Admin user password is applied by `foodtech-persist` seed code (argon2).

INSERT INTO role (name)
VALUES
    ('Admin'),
    ('Manager'),
    ('User'),
    ('Guest')
ON CONFLICT (name) DO NOTHING;

INSERT INTO industry (name, slug, sort_order)
VALUES
    ('Dairy', 'dairy', 10),
    ('Bakery', 'bakery', 20),
    ('Beverage', 'beverage', 30)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO equipment_category (parent_id, name, slug, sort_order)
SELECT NULL, 'Processing', 'processing', 10
WHERE NOT EXISTS (
    SELECT 1 FROM equipment_category WHERE slug = 'processing' AND parent_id IS NULL
);

INSERT INTO equipment_category (parent_id, name, slug, sort_order)
SELECT NULL, 'Packaging', 'packaging', 20
WHERE NOT EXISTS (
    SELECT 1 FROM equipment_category WHERE slug = 'packaging' AND parent_id IS NULL
);

INSERT INTO equipment_category (parent_id, name, slug, sort_order)
SELECT c.id, 'Mixers', 'mixers', 11
FROM equipment_category c
WHERE c.slug = 'processing'
  AND c.parent_id IS NULL
  AND NOT EXISTS (
      SELECT 1 FROM equipment_category WHERE slug = 'mixers' AND parent_id = c.id
  );

INSERT INTO manufacturer (name, country, website, contact_email)
SELECT 'Nordic Food Machines', 'SE', 'https://example.com/nfm', 'sales@example.com'
WHERE NOT EXISTS (
    SELECT 1 FROM manufacturer WHERE name = 'Nordic Food Machines'
);

INSERT INTO manufacturer (name, country, website, contact_email)
SELECT 'Alpine Process Kit', 'DE', 'https://example.com/apk', 'info@example.com'
WHERE NOT EXISTS (
    SELECT 1 FROM manufacturer WHERE name = 'Alpine Process Kit'
);

INSERT INTO end_product (name, slug, sort_order)
VALUES
    ('Yogurt', 'yogurt', 10),
    ('Cheese', 'cheese', 20),
    ('Bread', 'bread', 30)
ON CONFLICT (slug) DO NOTHING;

INSERT INTO equipment (
    name,
    slug,
    model,
    short_description,
    description,
    industry_id,
    equipment_category_id,
    manufacturer_id,
    is_published,
    created_at,
    updated_at
)
SELECT
    'Planetary Mixer PM-200',
    'planetary-mixer-pm-200',
    'PM-200',
    'Industrial planetary mixer for dairy and bakery batches.',
    'Sample published listing used for local catalog smoke tests.',
    i.id,
    c.id,
    m.id,
    TRUE,
    NOW(),
    NOW()
FROM industry i
CROSS JOIN equipment_category c
CROSS JOIN manufacturer m
WHERE i.slug = 'dairy'
  AND c.slug = 'mixers'
  AND m.name = 'Nordic Food Machines'
  AND NOT EXISTS (
      SELECT 1 FROM equipment e WHERE e.slug = 'planetary-mixer-pm-200'
  );

INSERT INTO equipment_image (equipment_id, url, alt_text, is_primary, sort_order)
SELECT e.id, '/img/no-image.png', 'Planetary Mixer PM-200', TRUE, 1
FROM equipment e
WHERE e.slug = 'planetary-mixer-pm-200'
  AND NOT EXISTS (
      SELECT 1 FROM equipment_image img WHERE img.equipment_id = e.id
  );

INSERT INTO equipment_spec (equipment_id, spec_key, spec_value, unit, sort_order)
SELECT e.id, 'Bowl capacity', '200', 'L', 1
FROM equipment e
WHERE e.slug = 'planetary-mixer-pm-200'
  AND NOT EXISTS (
      SELECT 1
      FROM equipment_spec s
      WHERE s.equipment_id = e.id AND s.spec_key = 'Bowl capacity'
  );

INSERT INTO equipment_end_product (equipment_id, end_product_id)
SELECT e.id, ep.id
FROM equipment e
CROSS JOIN end_product ep
WHERE e.slug = 'planetary-mixer-pm-200'
  AND ep.slug IN ('yogurt', 'cheese')
ON CONFLICT DO NOTHING;
