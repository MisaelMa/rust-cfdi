//! Cancelación de CFDI ante el SAT (SOAP, tipos y ensamblado de envelopes).
mod cancelacion_cfdi;
mod error;
mod soap;
mod types;

pub use cancelacion_cfdi::{
    CancelacionCfdi, SOAP_ACTION_ACEPTACION_RECHAZO, SOAP_ACTION_CANCELAR, SOAP_ACTION_PENDIENTES,
    URL_ACEPTACION_RECHAZO, URL_CANCELAR,
};
pub use error::CancelacionError;
pub use soap::{
    build_aceptacion_rechazo_request, build_cancelacion_xml, build_cancelar_request,
    build_consulta_pendientes_request, parse_aceptacion_rechazo_response, parse_cancelar_response,
    parse_pendientes_response,
};
pub use types::{
    AceptacionRechazoParams, AceptacionRechazoResult, CancelacionParams, CancelacionResult,
    CredentialLike, EstatusCancelacion, MotivoCancelacion, PendientesResult,
    RespuestaAceptacionRechazo, SatTokenLike,
};
