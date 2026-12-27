//! Structured JavaScript generation from functional modules.

mod generator;

use building_types::QueryResult;
use files::FileId;

pub(crate) use generator::identifier_is_binding;

use crate::error::ModuleResult;
use crate::module::Module;

pub fn convert_module<Q>(queries: &Q, file_id: FileId) -> QueryResult<ModuleResult<Module>>
where
    Q: crate::ExternalQueries,
{
    let functional = match queries.functional(file_id)? {
        Ok(functional) => functional,
        Err(error) => return Ok(Err(error.into())),
    };

    let foreign_kind = queries.foreign_file(file_id)?.map(|file| file.kind());
    let generator = generator::Generator::new(&functional, foreign_kind, queries)?;
    Ok(generator.generate())
}
