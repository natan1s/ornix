-- Ornix Platform — Test Fixtures
-- Minimal data for integration tests

-- Test tenant
INSERT INTO tenants (id, name, slug, status, settings) VALUES
    ('11111111-1111-1111-1111-111111111111', 'Test Tenant', 'test-tenant', 'active', '{}');

-- Test organization
INSERT INTO organizations (id, tenant_id, name, code, settings) VALUES
    ('22222222-2222-2222-2222-222222222222', '11111111-1111-1111-1111-111111111111', 'Test Org', 'TEST', '{}');

-- Test users
INSERT INTO users (id, tenant_id, email, display_name, status) VALUES
    ('33333333-3333-3333-3333-333333333331', '11111111-1111-1111-1111-111111111111', 'admin@test.com', 'Test Admin', 'active'),
    ('33333333-3333-3333-3333-333333333332', '11111111-1111-1111-1111-111111111111', 'user@test.com', 'Test User', 'active');

-- Test role
INSERT INTO roles (id, tenant_id, name, description, is_system) VALUES
    ('44444444-4444-4444-4444-444444444441', '11111111-1111-1111-1111-111111111111', 'test_admin', 'Test Admin Role', TRUE);

-- Test user-role
INSERT INTO user_roles (user_id, role_id, organization_id) VALUES
    ('33333333-3333-3333-3333-333333333331', '44444444-4444-4444-4444-444444444441', '22222222-2222-2222-2222-222222222222');
