mod bindings {
    wit_bindgen::generate!({ generate_all });

    use crate::ImportRecords;
    export!(ImportRecords);
}

mod download;
mod format;
mod import;
mod mapping;
mod read;

use crate::bindings::betty_blocks_types::data_api::data_api::{HelperContext, request};
use crate::bindings::betty_blocks_types::types3_2_0::types::{BettyModel, BettyValue};
use crate::bindings::exports::betty_blocks::import_records::import_records::{
    BettyFlatOutput, BettyUniqueBy, ColumnCheck as WitColumnCheck, Delimiter, FileType, Guest,
    JsonString,
};
use crate::import::{ColumnCheck, Options, Outcome, Params, UniqueProperty};

struct ImportRecords;

impl Guest for ImportRecords {
    #[allow(clippy::too_many_arguments)]
    fn import_records(
        helper_context: HelperContext,
        file: BettyValue,
        file_type: FileType,
        delimiter: Delimiter,
        model: BettyModel,
        import_mapping: JsonString,
        format_mapping: Option<JsonString>,
        default_mapping: Option<JsonString>,
        deduplicate: Option<bool>,
        unique_property: Option<BettyUniqueBy>,
        update_mapping: Option<JsonString>,
        column_check: WitColumnCheck,
    ) -> Result<BettyFlatOutput, String> {
        let url = download::file_url(&file)?;
        let format_mapping = format_mapping.unwrap_or_default();
        let default_mapping = default_mapping.unwrap_or_default();
        let update_mapping = update_mapping.unwrap_or_default();
        let unique_path = unique_property.unwrap_or_default();
        let names: Vec<&str> = unique_path.iter().map(|p| p.name.as_str()).collect();
        import::check_unique_path(&names)?;
        let params = Params::new(Options {
            model: &model.name,
            import_mapping: &import_mapping,
            format_mapping: &format_mapping,
            default_mapping: &default_mapping,
            deduplicate: deduplicate.unwrap_or(false),
            unique_property: unique_path.first().map(|property| UniqueProperty {
                name: &property.name,
                kind: &property.kind,
            }),
            update_mapping: &update_mapping,
            column_check: match column_check {
                WitColumnCheck::Off => ColumnCheck::Off,
                WitColumnCheck::Required => ColumnCheck::Required,
                WitColumnCheck::Mapped => ColumnCheck::Mapped,
                WitColumnCheck::Exact => ColumnCheck::Exact,
            },
        })?;

        // In a block, so the downloaded file (up to 100 MB) is freed before the import runs.
        let table = {
            let bytes = download::download(&url)?;
            match file_type {
                FileType::Csv => read::read_csv(
                    &bytes,
                    match delimiter {
                        Delimiter::Auto => None,
                        Delimiter::Semicolon => Some(b';'),
                        Delimiter::Comma => Some(b','),
                        Delimiter::Pipe => Some(b'|'),
                        Delimiter::Tab => Some(b'\t'),
                    },
                )?,
                FileType::Excel => read::read_excel(bytes)?,
            }
        };

        let outcome = import::run(&table, &params, &mut |query, variables| {
            request(&helper_context, query, variables)
        })?;
        Ok(match outcome {
            Outcome::Imported(summary) => BettyFlatOutput {
                result: summary.text(),
                column_errors: String::new(),
            },
            // Not an error: a failed step cannot be caught in an action, an output can be checked.
            // Result stays the summary of what was written: nothing.
            Outcome::ColumnMismatch(message) => BettyFlatOutput {
                result: import::Summary::default().text(),
                column_errors: message,
            },
        })
    }
}
