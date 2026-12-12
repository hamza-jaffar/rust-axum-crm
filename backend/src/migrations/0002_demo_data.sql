BEGIN;

-- Users
INSERT INTO users (name, email, password_hash, role)
VALUES
  ('Ayesha Khan', 'ayesha@example.com', '$2b$12$example_hash_ayesha', 'admin'),
  ('Bilal Ahmed', 'bilal@example.com', '$2b$12$example_hash_bilal', 'member'),
  ('Sara Malik', 'sara@example.com', '$2b$12$example_hash_sara', 'member');

-- Leads
INSERT INTO leads (name, email, phone, company, source, stage, status)
VALUES
  ('Hassan Raza', 'hassan@northstar.example', '+92-300-1112233', 'Northstar Labs', 'Website', 'New', 'Active'),
  ('Meera Shah', 'meera@brightpath.example', '+92-301-2223344', 'BrightPath', 'Referral', 'Contacted', 'Active'),
  ('Omar Siddiqui', 'omar@greenfield.example', '+92-302-3334455', 'Greenfield Co', 'Social Media', 'Qualified', 'Active'),
  ('Nadia Ali', 'nadia@oldclient.example', '+92-303-4445566', 'Old Client Ltd', 'Email', 'Unqualified', 'Inactive');

-- Customers
INSERT INTO customers (name, email, phone, company, notes)
VALUES
  ('Zain Abbas', 'zain@acme.example', '+92-304-5556677', 'Acme Solutions', 'Interested in an annual plan.'),
  ('Fatima Noor', 'fatima@orbit.example', '+92-305-6667788', 'Orbit Systems', 'Prefers email communication.'),
  ('Usman Tariq', 'usman@pixel.example', '+92-306-7778899', 'Pixel Works', 'Existing customer; renewal due this year.');

-- Deals
INSERT INTO deals (name, customer_id, amount, stage, expected_close)
VALUES
  ('Acme CRM rollout', (SELECT id FROM customers WHERE email = 'zain@acme.example'), 12500.00, 'Proposal', DATE '2027-01-20'),
  ('Orbit annual subscription', (SELECT id FROM customers WHERE email = 'fatima@orbit.example'), 8400.00, 'Negotiation', DATE '2027-02-15'),
  ('Pixel renewal', (SELECT id FROM customers WHERE email = 'usman@pixel.example'), 5600.00, 'Won', DATE '2026-11-30'),
  ('New prospect deal', NULL, 2500.00, 'New', DATE '2027-03-10');

-- Activities
INSERT INTO activities (title, related_to, activity_type, due_at, status, notes, created_by)
VALUES
  ('Call about rollout timeline', 'Acme CRM rollout', 'Call', NOW() + INTERVAL '1 day', 'Pending', 'Discuss launch dates and team size.', (SELECT id FROM users WHERE email = 'ayesha@example.com')),
  ('Send revised proposal', 'Orbit annual subscription', 'Email', NOW() + INTERVAL '2 days', 'Pending', 'Include the requested support options.', (SELECT id FROM users WHERE email = 'bilal@example.com')),
  ('Renewal planning meeting', 'Pixel renewal', 'Meeting', NOW() - INTERVAL '3 days', 'Completed', 'Reviewed renewal requirements.', (SELECT id FROM users WHERE email = 'sara@example.com')),
  ('Follow up with new prospect', 'New prospect deal', 'Task', NOW() + INTERVAL '4 days', 'Pending', 'Confirm budget and decision process.', NULL);

-- Reports
INSERT INTO reports (title, date_from, date_to, format, created_by)
VALUES
  ('November sales summary', DATE '2026-11-01', DATE '2026-11-30', 'PDF', (SELECT id FROM users WHERE email = 'ayesha@example.com')),
  ('Q4 pipeline export', DATE '2026-10-01', DATE '2026-12-31', 'CSV', (SELECT id FROM users WHERE email = 'bilal@example.com'));

COMMIT;
