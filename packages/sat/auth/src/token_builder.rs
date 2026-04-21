use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildAuthTokenParams {
    pub certificate_base64: String,
    pub created: String,
    pub expires: String,
    pub digest: String,
    pub signature: String,
    pub token_id: String,
}

pub fn build_auth_token(params: &BuildAuthTokenParams) -> String {
    format!(
        concat!(
            "<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" xmlns:u=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd\">",
            "<s:Header>",
            "<o:Security xmlns:o=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd\" s:mustUnderstand=\"1\">",
            "<u:Timestamp u:Id=\"_0\">",
            "<u:Created>{}</u:Created>",
            "<u:Expires>{}</u:Expires>",
            "</u:Timestamp>",
            "<o:BinarySecurityToken u:Id=\"{}\" ValueType=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-x509-token-profile-1.0#X509v3\" EncodingType=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary\">{}</o:BinarySecurityToken>",
            "<Signature xmlns=\"http://www.w3.org/2000/09/xmldsig#\">",
            "<SignedInfo>",
            "<CanonicalizationMethod Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"/>",
            "<SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#rsa-sha256\"/>",
            "<Reference URI=\"#_0\">",
            "<Transforms>",
            "<Transform Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"/>",
            "</Transforms>",
            "<DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/>",
            "<DigestValue>{}</DigestValue>",
            "</Reference>",
            "</SignedInfo>",
            "<SignatureValue>{}</SignatureValue>",
            "<KeyInfo>",
            "<o:SecurityTokenReference>",
            "<o:Reference ValueType=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-x509-token-profile-1.0#X509v3\" URI=\"#{2}\"/>",
            "</o:SecurityTokenReference>",
            "</KeyInfo>",
            "</Signature>",
            "</o:Security>",
            "</s:Header>",
            "<s:Body>",
            "<Autentica xmlns=\"http://DescargaMasivaTerceros.gob.mx\"/>",
            "</s:Body>",
            "</s:Envelope>"
        ),
        params.created,
        params.expires,
        params.token_id,
        params.certificate_base64,
        params.digest,
        params.signature,
    )
}

pub fn build_timestamp_fragment(created: &str, expires: &str) -> String {
    format!(
        concat!(
            "<u:Timestamp xmlns:u=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd\" u:Id=\"_0\">",
            "<u:Created>{}</u:Created>",
            "<u:Expires>{}</u:Expires>",
            "</u:Timestamp>"
        ),
        created,
        expires
    )
}

pub fn build_signed_info_fragment(digest: &str) -> String {
    format!(
        concat!(
            "<SignedInfo xmlns=\"http://www.w3.org/2000/09/xmldsig#\">",
            "<CanonicalizationMethod Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"/>",
            "<SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#rsa-sha256\"/>",
            "<Reference URI=\"#_0\">",
            "<Transforms>",
            "<Transform Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"/>",
            "</Transforms>",
            "<DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/>",
            "<DigestValue>{}</DigestValue>",
            "</Reference>",
            "</SignedInfo>"
        ),
        digest
    )
}
