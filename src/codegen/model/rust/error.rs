use heck::ToUpperCamelCase;

use super::super::ErrorCode;

pub struct ErrorCodeFragments {
    pub variant: String,
    pub from_code: String,
    pub error_id: String,
    pub message: String,
}

impl ErrorCode {
    pub fn rust_codegen(&self) -> ErrorCodeFragments {
        let name = if self.name == "NONE" && self.value == 0 {
            String::from("Success")
        } else {
            self.name.to_upper_camel_case()
        };
        let value = self.value;
        let prompt = format!("{:?}", self.prompt);
        ErrorCodeFragments {
            variant: format!("    #[doc = {prompt}]\n    {name} = {value},\n"),
            from_code: format!("            {value} => Self::{name},\n"),
            error_id: format!("            Self::{name} => {value},\n"),
            message: format!("            Self::{name} => {prompt},\n"),
        }
    }
}
