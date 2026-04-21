//! Builders y parsers SOAP para cancelación / aceptación (SAT).
use crate::error::CancelacionError;
use crate::types::{
    AceptacionRechazoParams, AceptacionRechazoResult, CancelacionParams, CancelacionResult,
    EstatusCancelacion, PendientesResult,
};
use regex::Regex;

/// Construye el XML de cancelación firmado con CSD (estructura SAT).
pub fn build_cancelacion_xml(
    params: &CancelacionParams,
    rfc_emisor: &str,
    fecha: &str,
    cert: &str,
    signature_value: &str,
    serial_number: &str,
) -> String {
    let folio_attr = if params.motivo.as_str() == "01" {
        params
            .folio_sustitucion
            .as_ref()
            .map(|f| format!(r#" FolioSustitucion="{}""#, escape_xml_attr(f)))
            .unwrap_or_default()
    } else {
        String::new()
    };

    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<Cancelacion xmlns="http://cancelacfd.sat.gob.mx"
             xmlns:xsd="http://www.w3.org/2001/XMLSchema"
             xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
             RfcEmisor="{}"
             Fecha="{}">
  <Folios>
    <Folio UUID="{}"
           Motivo="{}"{} />
  </Folios>
  <Signature xmlns="http://www.w3.org/2000/09/xmldsig#">
    <SignedInfo>
      <CanonicalizationMethod Algorithm="http://www.w3.org/TR/2001/REC-xml-c14n-20010315"/>
      <SignatureMethod Algorithm="http://www.w3.org/2001/04/xmldsig-more#rsa-sha256"/>
      <Reference URI="">
        <Transforms>
          <Transform Algorithm="http://www.w3.org/2000/09/xmldsig#enveloped-signature"/>
        </Transforms>
        <DigestMethod Algorithm="http://www.w3.org/2001/04/xmlenc#sha256"/>
        <DigestValue></DigestValue>
      </Reference>
    </SignedInfo>
    <SignatureValue>{}</SignatureValue>
    <KeyInfo>
      <X509Data>
        <X509IssuerSerial>
          <X509SerialNumber>{}</X509SerialNumber>
        </X509IssuerSerial>
        <X509Certificate>{}</X509Certificate>
      </X509Data>
    </KeyInfo>
  </Signature>
</Cancelacion>"#,
        escape_xml_attr(rfc_emisor),
        escape_xml_attr(fecha),
        escape_xml_attr(&params.uuid),
        params.motivo.as_str(),
        folio_attr,
        signature_value,
        escape_xml_attr(serial_number),
        cert
    )
}

fn escape_xml_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_xml_content(xml: &str) -> String {
    xml.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Envelope SOAP `CancelaCFD`.
pub fn build_cancelar_request(
    cancelacion_xml: &str,
    token: &str,
    cert: &str,
    _signature_value: &str,
) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"
            xmlns:u="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd">
  <s:Header>
    <o:Security xmlns:o="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd"
                s:mustUnderstand="1">
      <u:Timestamp>
        <u:Created>{}</u:Created>
      </u:Timestamp>
      <o:BinarySecurityToken
        ValueType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-x509-token-profile-1.0#X509v3"
        EncodingType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary">
        {}
      </o:BinarySecurityToken>
    </o:Security>
  </s:Header>
  <s:Body>
    <CancelaCFD xmlns="http://tempuri.org/">
      <Cancelacion>{}</Cancelacion>
    </CancelaCFD>
  </s:Body>
</s:Envelope>"#,
        escape_xml_content(token),
        cert.trim(),
        escape_xml_content(cancelacion_xml)
    )
}

fn extract_tag(xml: &str, local_name: &str) -> String {
    let re = Regex::new(&format!(
        r"(?i)<(?:[a-zA-Z0-9_]+:)?{}[^>]*>([\s\S]*?)</(?:[a-zA-Z0-9_]+:)?{}>",
        regex::escape(local_name),
        regex::escape(local_name)
    ))
    .unwrap();
    re.captures(xml)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_default()
}

fn extract_attr(xml: &str, attr_name: &str) -> String {
    let re = Regex::new(&format!(r#"(?i){}=["']([^"']*)["']"#, regex::escape(attr_name))).unwrap();
    re.captures(xml)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}

/// Parsea respuesta `CancelaCFD`.
pub fn parse_cancelar_response(xml: &str) -> Result<CancelacionResult, CancelacionError> {
    if xml.contains("<faultcode>") || xml.contains(":Fault>") {
        let fault = extract_tag(xml, "faultstring");
        return Err(CancelacionError::SoapFault(if fault.is_empty() {
            "Error desconocido del servicio de cancelación".into()
        } else {
            fault
        }));
    }

    let folio_tag = {
        let t = extract_tag(xml, "Folio");
        if t.is_empty() {
            extract_tag(xml, "CancelaCFDResult")
        } else {
            t
        }
    };

    let block = if folio_tag.is_empty() {
        xml.to_string()
    } else {
        folio_tag.clone()
    };

    let uuid = {
        let a = extract_attr(&block, "UUID");
        if !a.is_empty() {
            a
        } else {
            extract_attr(xml, "UUID")
        }
    };

    let estatus_raw = {
        let a = extract_attr(&block, "EstatusUUID");
        if !a.is_empty() {
            a
        } else {
            extract_attr(xml, "EstatusUUID")
        }
    };

    let cod_estatus = {
        let a = extract_attr(xml, "CodEstatus");
        if !a.is_empty() {
            a
        } else {
            extract_tag(xml, "CodEstatus")
        }
    };

    let mensaje = {
        let a = extract_attr(xml, "Mensaje");
        if !a.is_empty() {
            a
        } else {
            extract_tag(xml, "Mensaje")
        }
    };

    let estatus = match estatus_raw.as_str() {
        "201" | "Cancelado" => EstatusCancelacion::Cancelado,
        "202" | "EnProceso" => EstatusCancelacion::EnProceso,
        _ => EstatusCancelacion::EnProceso,
    };

    Ok(CancelacionResult {
        uuid,
        estatus,
        cod_estatus,
        mensaje,
    })
}

pub fn build_aceptacion_rechazo_request(
    params: &AceptacionRechazoParams,
    token: &str,
    cert: &str,
    signature_value: &str,
    fecha: &str,
) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"
            xmlns:u="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd">
  <s:Header>
    <o:Security xmlns:o="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd"
                s:mustUnderstand="1">
      <u:Timestamp>
        <u:Created>{}</u:Created>
      </u:Timestamp>
      <o:BinarySecurityToken
        ValueType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-x509-token-profile-1.0#X509v3"
        EncodingType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary">
        {}
      </o:BinarySecurityToken>
    </o:Security>
  </s:Header>
  <s:Body>
    <ProcesarRespuesta xmlns="http://cancelacfd.sat.gob.mx/">
      <RfcReceptor>{}</RfcReceptor>
      <UUID>{}</UUID>
      <Respuesta>{}</Respuesta>
      <Fecha>{}</Fecha>
      <Signature xmlns="http://www.w3.org/2000/09/xmldsig#">
        <SignedInfo>
          <CanonicalizationMethod Algorithm="http://www.w3.org/TR/2001/REC-xml-c14n-20010315"/>
          <SignatureMethod Algorithm="http://www.w3.org/2001/04/xmldsig-more#rsa-sha256"/>
          <Reference URI="">
            <Transforms>
              <Transform Algorithm="http://www.w3.org/2000/09/xmldsig#enveloped-signature"/>
            </Transforms>
            <DigestMethod Algorithm="http://www.w3.org/2001/04/xmlenc#sha256"/>
            <DigestValue></DigestValue>
          </Reference>
        </SignedInfo>
        <SignatureValue>{}</SignatureValue>
        <KeyInfo>
          <X509Data>
            <X509Certificate>{}</X509Certificate>
          </X509Data>
        </KeyInfo>
      </Signature>
    </ProcesarRespuesta>
  </s:Body>
</s:Envelope>"#,
        escape_xml_content(token),
        cert.trim(),
        escape_xml_content(&params.rfc_receptor),
        escape_xml_content(&params.uuid),
        params.respuesta.as_str(),
        escape_xml_content(fecha),
        signature_value,
        cert.trim()
    )
}

pub fn build_consulta_pendientes_request(
    rfc_receptor: &str,
    token: &str,
    cert: &str,
    _signature_value: &str,
) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"
            xmlns:u="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd">
  <s:Header>
    <o:Security xmlns:o="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd"
                s:mustUnderstand="1">
      <u:Timestamp>
        <u:Created>{}</u:Created>
      </u:Timestamp>
      <o:BinarySecurityToken
        ValueType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-x509-token-profile-1.0#X509v3"
        EncodingType="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary">
        {}
      </o:BinarySecurityToken>
    </o:Security>
  </s:Header>
  <s:Body>
    <ConsultaPendientes xmlns="http://cancelacfd.sat.gob.mx/">
      <RfcReceptor>{}</RfcReceptor>
    </ConsultaPendientes>
  </s:Body>
</s:Envelope>"#,
        escape_xml_content(token),
        cert.trim(),
        escape_xml_content(rfc_receptor)
    )
}

pub fn parse_aceptacion_rechazo_response(
    xml: &str,
) -> Result<AceptacionRechazoResult, CancelacionError> {
    if xml.contains("<faultcode>") || xml.contains(":Fault>") {
        let fault = extract_tag(xml, "faultstring");
        return Err(CancelacionError::SoapFault(if fault.is_empty() {
            "Error desconocido del servicio".into()
        } else {
            fault
        }));
    }
    let uuid = {
        let a = extract_attr(xml, "UUID");
        if !a.is_empty() {
            a
        } else {
            extract_tag(xml, "UUID")
        }
    };
    let cod_estatus = {
        let a = extract_attr(xml, "CodEstatus");
        if !a.is_empty() {
            a
        } else {
            extract_tag(xml, "CodEstatus")
        }
    };
    let mensaje = {
        let a = extract_attr(xml, "Mensaje");
        if !a.is_empty() {
            a
        } else {
            extract_tag(xml, "Mensaje")
        }
    };
    Ok(AceptacionRechazoResult {
        uuid,
        cod_estatus,
        mensaje,
    })
}

pub fn parse_pendientes_response(xml: &str) -> Result<Vec<PendientesResult>, CancelacionError> {
    if xml.contains("<faultcode>") || xml.contains(":Fault>") {
        let fault = extract_tag(xml, "faultstring");
        return Err(CancelacionError::SoapFault(if fault.is_empty() {
            "Error desconocido del servicio".into()
        } else {
            fault
        }));
    }
    let re = Regex::new(r"(?i)<(?:[a-zA-Z0-9_]+:)?UUID[^>]*>([^<]+)</(?:[a-zA-Z0-9_]+:)?UUID>")
        .unwrap();
    let mut results = Vec::new();
    for m in re.captures_iter(xml) {
        let uuid = m.get(1).map(|g| g.as_str().trim().to_string()).unwrap_or_default();
        let start = m.get(0).map(|g| g.start()).unwrap_or(0);
        let end = m.get(0).map(|g| g.end()).unwrap_or(0);
        let lo = start.saturating_sub(500);
        let hi = (end + 500).min(xml.len());
        let block = &xml[lo..hi];
        let rfc_emisor = {
            let t = extract_tag(block, "RfcEmisor");
            if !t.is_empty() {
                t
            } else {
                extract_attr(block, "RfcEmisor")
            }
        };
        let fecha_solicitud = {
            let t = extract_tag(block, "FechaSolicitud");
            if !t.is_empty() {
                t
            } else {
                extract_attr(block, "FechaSolicitud")
            }
        };
        results.push(PendientesResult {
            uuid,
            rfc_emisor,
            fecha_solicitud,
        });
    }
    Ok(results)
}
