-- Run from the repository root. A failed load rolls back both tables.
BEGIN;
CREATE OR REPLACE TABLE impressions AS
SELECT * FROM read_csv('data/synthetic/tables/impressions.csv', columns = {
    'impression_id': 'BIGINT', 'campaign_id': 'VARCHAR', 'device_id': 'BIGINT',
    'impression_at': 'TIMESTAMP', 'placement': 'VARCHAR'
});
CREATE OR REPLACE TABLE household_membership AS
SELECT * FROM read_csv('data/synthetic/tables/household_membership.csv', columns = {
    'graph_version': 'VARCHAR', 'device_id': 'BIGINT', 'household_id': 'BIGINT'
});
COMMIT;
