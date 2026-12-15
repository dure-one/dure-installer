/// Encodes "bizno:phone" as a Z85-encoded DNS TXT record value.
///
/// Returns `"dure-biz-kr=<z85>"`. Input is zero-padded to a 4-byte boundary
/// before encoding so the z85 crate's aligned `encode` can be used.

pub fn encode_biz_txt(reg_no: &str, phone: &str) -> String {
    let raw = format!("{}:{}", reg_no.trim(), phone.trim());
    let encoded = z85_encode_padded(raw.as_bytes());
    format!("dure-biz-kr={}", encoded)
}

fn z85_encode_padded(data: &[u8]) -> String {
    let padding = (4 - data.len() % 4) % 4;
    let mut padded = data.to_vec();
    padded.resize(padded.len() + padding, 0);
    z85::encode(&padded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_biz_txt_has_prefix() {
        let r = encode_biz_txt("01234567890", "01084794650");
        assert!(r.starts_with("dure-biz-kr="), "got: {r}");
    }

    #[test]
    fn encode_biz_txt_deterministic() {
        let a = encode_biz_txt("12345", "0101");
        let b = encode_biz_txt("12345", "0101");
        assert_eq!(a, b);
    }

    #[test]
    fn encode_biz_txt_varies_by_input() {
        let a = encode_biz_txt("11111", "22222");
        let b = encode_biz_txt("33333", "44444");
        assert_ne!(a, b);
    }
}
