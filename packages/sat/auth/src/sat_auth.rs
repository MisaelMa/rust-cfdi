use crate::token_builder::{build_auth_token, build_signed_info_fragment, build_timestamp_fragment, BuildAuthTokenParams};
use crate::types::{CredentialLike, SatToken};
use crate::xml_signer::{canonicalize, sha256_digest};
use crate::SatAuthError;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use regex::Regex;
use uuid::Uuid;

pub const AUTH_URL: &str =
    "https://cfdidescargamasivasolicitud.clouda.sat.gob.mx/Autenticacion/Autenticacion.svc";
pub const SOAP_ACTION: &str = "http://DescargaMasivaTerceros.gob.mx/IAutenticacion/Autentica";

pub struct SatAuth<C: CredentialLike> {
    credential: C,
}

impl<C: CredentialLike> SatAuth<C> {
    pub fn new(credential: C) -> Self {
        Self { credential }
    }

    /// Ensambla el envelope SOAP de autenticación (sin enviarlo).
    pub fn build_authenticate_envelope(&self) -> Result<(String, SatToken), SatAuthError> {
        let created = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let expires_dt = chrono::Utc::now() + chrono::Duration::minutes(5);
        let expires = expires_dt.to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let token_id = format!("uuid-{}", Uuid::new_v4());

        let timestamp_fragment = build_timestamp_fragment(&created, &expires);
        let canonical_timestamp = canonicalize(&timestamp_fragment);
        let digest = sha256_digest(&canonical_timestamp);

        let signed_info_fragment = build_signed_info_fragment(&digest);
        let canonical_signed_info = canonicalize(&signed_info_fragment);
        let signature = self
            .credential
            .sign_rsa_sha256(&canonical_signed_info)
            .map_err(SatAuthError::Other)?;

        let cert_der = self.credential.certificate_der();
        let certificate_base64 = B64.encode(cert_der);

        let envelope = build_auth_token(&BuildAuthTokenParams {
            certificate_base64,
            created: created.clone(),
            expires: expires.clone(),
            digest,
            signature,
            token_id,
        });

        let token_preview = SatToken {
            value: String::new(),
            created_iso: created,
            expires_iso: expires,
        };

        Ok((envelope, token_preview))
    }

    /// Parsea la respuesta SOAP y extrae el token (equivalente a `_parseToken` en Node).
    pub fn parse_authenticate_response(
        soap_response: &str,
        created_iso: String,
        expires_iso: String,
    ) -> Result<SatToken, SatAuthError> {
        let re = Regex::new(r"(?i)<(?:[^:>]+:)?AutenticaResult[^>]*>([^<]+)</(?:[^:>]+:)?AutenticaResult>")
            .map_err(|e| SatAuthError::Other(e.to_string()))?;
        let value = re
            .captures(soap_response)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().trim().to_string())
            .filter(|s| !s.is_empty())
            .ok_or(SatAuthError::TokenParse)?;
        Ok(SatToken {
            value,
            created_iso,
            expires_iso,
        })
    }

    /// Flujo completo requiere cliente HTTP; aquí devolvemos error para forzar uso de `build_authenticate_envelope`.
    pub async fn authenticate(&self) -> Result<SatToken, SatAuthError> {
        let (_env, _preview) = self.build_authenticate_envelope()?;
        Err(SatAuthError::RequestFailed(
            "HTTP client not included; use build_authenticate_envelope + parse_authenticate_response"
                .into(),
        ))
    }
}
