use crate::error::CancelacionError;
use crate::soap::{
    build_aceptacion_rechazo_request, build_cancelacion_xml, build_cancelar_request,
    build_consulta_pendientes_request, parse_aceptacion_rechazo_response, parse_cancelar_response,
    parse_pendientes_response,
};
use crate::types::{
    AceptacionRechazoParams, AceptacionRechazoResult, CancelacionParams, CancelacionResult,
    CredentialLike, PendientesResult, SatTokenLike,
};

pub const URL_CANCELAR: &str = "https://cancelacfd.sat.gob.mx/CancelaCFDService.svc";
pub const URL_ACEPTACION_RECHAZO: &str =
    "https://cancelacfd.sat.gob.mx/AceptacionRechazo/AceptacionRechazoService.svc";
pub const SOAP_ACTION_CANCELAR: &str = "http://cancelacfd.sat.gob.mx/ICancelaCFDService/CancelaCFD";
pub const SOAP_ACTION_ACEPTACION_RECHAZO: &str =
    "http://cancelacfd.sat.gob.mx/IAceptacionRechazoService/ProcesarRespuesta";
pub const SOAP_ACTION_PENDIENTES: &str =
    "http://cancelacfd.sat.gob.mx/IAceptacionRechazoService/ConsultaPendientes";

/// Cliente para los webservices de cancelación de CFDI del SAT (ensambla SOAP; HTTP queda al caller).
pub struct CancelacionCfdi<T: SatTokenLike, C: CredentialLike> {
    token: T,
    credential: C,
}

impl<T: SatTokenLike, C: CredentialLike> CancelacionCfdi<T, C> {
    pub fn new(token: T, credential: C) -> Self {
        Self { token, credential }
    }

    fn sign_components(&self, content: &str) -> Result<(String, String, String), CancelacionError> {
        let signature_value = self.credential.sign_rsa_sha256_base64(content)?;
        let cert = self.credential.certificate_pem_base64_body();
        let serial_number = self.credential.certificate_serial_number();
        Ok((cert, signature_value, serial_number))
    }

    /// Construye el cuerpo SOAP listo para POST a `URL_CANCELAR`.
    pub fn build_cancelar_envelope(&self, params: &CancelacionParams) -> Result<String, CancelacionError> {
        let rfc_emisor = if params.rfc_emisor.is_empty() {
            self.credential.rfc()
        } else {
            params.rfc_emisor.clone()
        };
        let fecha = utc_iso_no_millis();
        let (cert, signature_value, serial_number) =
            self.sign_components(&format!("CancelaCFD-{}", params.uuid))?;
        let cancelacion_xml = build_cancelacion_xml(
            params,
            &rfc_emisor,
            &fecha,
            &cert,
            &signature_value,
            &serial_number,
        );
        Ok(build_cancelar_request(
            &cancelacion_xml,
            self.token.token_value(),
            &cert,
            &signature_value,
        ))
    }

    /// Parsea la respuesta cruda del servicio de cancelación.
    pub fn parse_cancelar(&self, xml: &str) -> Result<CancelacionResult, CancelacionError> {
        parse_cancelar_response(xml)
    }

    pub fn build_aceptacion_rechazo_envelope(
        &self,
        params: &AceptacionRechazoParams,
    ) -> Result<String, CancelacionError> {
        let fecha = utc_iso_no_millis();
        let (cert, signature_value, _sn) =
            self.sign_components(&format!("AceptacionRechazo-{}", params.uuid))?;
        Ok(build_aceptacion_rechazo_request(
            params,
            self.token.token_value(),
            &cert,
            &signature_value,
            &fecha,
        ))
    }

    pub fn parse_aceptacion_rechazo(
        &self,
        xml: &str,
    ) -> Result<AceptacionRechazoResult, CancelacionError> {
        parse_aceptacion_rechazo_response(xml)
    }

    pub fn build_consulta_pendientes_envelope(&self) -> Result<String, CancelacionError> {
        let rfc = self.credential.rfc();
        let (cert, signature_value, _sn) =
            self.sign_components(&format!("ConsultaPendientes-{rfc}"))?;
        Ok(build_consulta_pendientes_request(
            &rfc,
            self.token.token_value(),
            &cert,
            &signature_value,
        ))
    }

    pub fn parse_pendientes(&self, xml: &str) -> Result<Vec<PendientesResult>, CancelacionError> {
        parse_pendientes_response(xml)
    }
}

fn utc_iso_no_millis() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}
