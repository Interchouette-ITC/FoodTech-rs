-- Idempotent catalog seed for FoodTech-rs (lookups + sample published listing).
-- Admin user password is applied by `foodtech-persist` seed code (argon2).

INSERT INTO role (name)
VALUES
    ('Admin'),
    ('Manager'),
    ('User'),
    ('Guest'),
    ('Moderator')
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
    'Stainless steel planetary mixer with a 200 L bowl for dough, batters, creams and fillings.',
    'The PM-200 is a floor-standing planetary mixer for bakeries, pastry shops and food production kitchens. Its 200 L stainless steel bowl and three-speed planetary drive handle bread and pizza dough, sponge batters, buttercreams and fruit fillings. The bowl is raised and lowered by a motorised lift, and the safety guard stops the drive when opened. Supplied with a dough hook, flat beater and wire whisk.',
    i.id,
    c.id,
    m.id,
    TRUE,
    NOW(),
    NOW()
FROM industry i
CROSS JOIN equipment_category c
CROSS JOIN manufacturer m
WHERE i.slug = 'bakery'
  AND c.slug = 'mixers'
  AND m.name = 'Nordic Food Machines'
  AND NOT EXISTS (
      SELECT 1 FROM equipment e WHERE e.slug = 'planetary-mixer-pm-200'
  );

INSERT INTO equipment_image (equipment_id, url, alt_text, is_primary, sort_order)
SELECT e.id, '/images/planetary-mixer-pm-200.jpg', 'Stainless steel planetary mixer PM-200 with a 200 L bowl', TRUE, 1
FROM equipment e
WHERE e.slug = 'planetary-mixer-pm-200'
  AND NOT EXISTS (
      SELECT 1 FROM equipment_image img WHERE img.equipment_id = e.id
  );

UPDATE equipment_image
SET url = '/images/no-image.png'
WHERE url = '/img/no-image.png';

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
  AND ep.slug IN ('bread')
ON CONFLICT DO NOTHING;

-- Demo content refresh for the PM-200 sample listing. Runs on every start, so
-- existing rows are brought in line with the seed above without creating duplicates.
UPDATE equipment
SET short_description = 'Stainless steel planetary mixer with a 200 L bowl for dough, batters, creams and fillings.',
    description = 'The PM-200 is a floor-standing planetary mixer for bakeries, pastry shops and food production kitchens. Its 200 L stainless steel bowl and three-speed planetary drive handle bread and pizza dough, sponge batters, buttercreams and fruit fillings. The bowl is raised and lowered by a motorised lift, and the safety guard stops the drive when opened. Supplied with a dough hook, flat beater and wire whisk.',
    industry_id = (SELECT id FROM industry WHERE slug = 'bakery'),
    updated_at = NOW()
WHERE slug = 'planetary-mixer-pm-200';

UPDATE equipment_image
SET url = '/images/planetary-mixer-pm-200.jpg',
    alt_text = 'Stainless steel planetary mixer PM-200 with a 200 L bowl'
WHERE url = '/images/no-image.png'
  AND equipment_id = (SELECT id FROM equipment WHERE slug = 'planetary-mixer-pm-200');

DELETE FROM equipment_end_product
WHERE equipment_id = (SELECT id FROM equipment WHERE slug = 'planetary-mixer-pm-200')
  AND end_product_id IN (SELECT id FROM end_product WHERE slug IN ('yogurt', 'cheese'));

INSERT INTO equipment_end_product (equipment_id, end_product_id)
SELECT e.id, ep.id
FROM equipment e
CROSS JOIN end_product ep
WHERE e.slug = 'planetary-mixer-pm-200'
  AND ep.slug = 'bread'
ON CONFLICT DO NOTHING;

INSERT INTO equipment_spec (equipment_id, spec_key, spec_value, unit, sort_order)
SELECT e.id, v.spec_key, v.spec_value, v.unit, v.sort_order
FROM equipment e
CROSS JOIN (VALUES
    ('Motor power', '5.5', 'kW', 2),
    ('Power supply', '400 V, 3-phase, 50 Hz', NULL, 3),
    ('Speeds', '3 (planetary drive)', NULL, 4),
    ('Bowl material', 'Stainless steel AISI 304', NULL, 5),
    ('Standard attachments', 'Dough hook, flat beater, wire whisk', NULL, 6),
    ('Bowl lift', 'Motorised', NULL, 7),
    ('Dimensions (L x W x H)', '1450 x 950 x 1750', 'mm', 8),
    ('Weight', '620', 'kg', 9)
) AS v(spec_key, spec_value, unit, sort_order)
WHERE e.slug = 'planetary-mixer-pm-200'
  AND NOT EXISTS (
      SELECT 1 FROM equipment_spec s
      WHERE s.equipment_id = e.id AND s.spec_key = v.spec_key
  );
