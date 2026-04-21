use crate::types::{PacProvider, TimbradoRequest, TimbradoResult};

#[derive(Debug, Default)]
pub struct FinkokProvider;

impl PacProvider for FinkokProvider {
    fn timbrar(&self, _req: &TimbradoRequest) -> Result<TimbradoResult, String> {
        Err("not implemented".into())
    }
}
