SELECT
    membership.graph_version,
    count(*) AS impressions,
    count(DISTINCT membership.household_id) AS household_reach,
    round(count(*)::DOUBLE / count(DISTINCT membership.household_id), 2) AS avg_frequency
FROM impressions
JOIN household_membership AS membership USING (device_id)
WHERE impressions.campaign_id = 'C-104'
GROUP BY membership.graph_version
ORDER BY membership.graph_version;
