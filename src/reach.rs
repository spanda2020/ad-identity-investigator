use std::path::Path;

use duckdb::{AccessMode, Config, Connection};

use crate::Result;

const DATABASE: &str = "target/synthetic-ads.duckdb";
const REACH_SQL: &str = include_str!("../data/synthetic/tables/reach.sql");

pub fn print_comparison() -> Result<()> {
    if !Path::new(DATABASE).is_file() {
        return Err("Synthetic ads database is missing. Run the DuckDB load.sql command in README.md first.".into());
    }
    let config = Config::default().access_mode(AccessMode::ReadOnly)?;
    let connection = Connection::open_with_flags(DATABASE, config)?;
    let mut statement = connection.prepare(REACH_SQL)?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>("graph_version")?,
            row.get::<_, i64>("impressions")?,
            row.get::<_, i64>("household_reach")?,
            row.get::<_, f64>("avg_frequency")?,
        ))
    })?;

    println!("C-104 household reach comparison");
    for row in rows {
        let (version, impressions, reach, frequency) = row?;
        println!(
            "{version}: {impressions} impressions, {reach} households reached, {frequency:.2} average frequency"
        );
    }
    Ok(())
}
