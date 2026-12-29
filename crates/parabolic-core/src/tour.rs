use crate::database;
use rusqlite::params;
use strum::VariantArray;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] database::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, VariantArray)]
#[repr(u8)]
pub enum Tour {
    LegalDisclaimer = 0,
    NewRustEngine = 1,
}

impl Tour {
    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        let key = row.get::<_, u8>(0)?;
        Tour::VARIANTS
            .iter()
            .copied()
            .find(|tour| *tour as u8 == key)
            .ok_or(rusqlite::Error::IntegralValueOutOfRange(0, key.into()))
    }
}

pub fn complete_tour(tour: Tour) -> Result<(), Error> {
    database::connect()?.execute(
        "INSERT OR REPLACE INTO tours (key, completed) VALUES (?, TRUE)",
        params![tour as u8],
    )?;
    Ok(())
}

pub fn completed_tours() -> Result<Vec<Tour>, Error> {
    let connection = database::connect()?;
    let mut statement = connection.prepare("SELECT key FROM tours WHERE completed ORDER BY key")?;
    Ok(statement
        .query_map([], Tour::from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn incomplete_tours() -> Result<Vec<Tour>, Error> {
    let completed = completed_tours()?;
    Ok(Tour::VARIANTS
        .iter()
        .copied()
        .filter(|tour| !completed.contains(tour))
        .collect())
}
