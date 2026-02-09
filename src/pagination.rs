use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub created_at: OffsetDateTime,
    pub id: Uuid,
}

pub fn encode_cursor(cursor: Cursor) -> String {
    let ts = cursor
        .created_at
        .format(&Rfc3339)
        .unwrap_or_else(|_| "".to_string());
    let raw = format!("{ts}|{}", cursor.id);
    URL_SAFE_NO_PAD.encode(raw)
}

pub fn decode_cursor(value: &str) -> Option<Cursor> {
    let decoded = URL_SAFE_NO_PAD.decode(value).ok()?;
    let raw = String::from_utf8(decoded).ok()?;
    let mut parts = raw.split('|');
    let ts = parts.next()?;
    let id = parts.next()?;
    let created_at = OffsetDateTime::parse(ts, &Rfc3339).ok()?;
    let id = Uuid::parse_str(id).ok()?;
    Some(Cursor { created_at, id })
}

#[cfg(test)]
mod tests {
    use super::{decode_cursor, encode_cursor, Cursor};
    use time::OffsetDateTime;
    use uuid::Uuid;

    #[test]
    fn cursor_roundtrip() {
        let cursor = Cursor {
            created_at: OffsetDateTime::now_utc(),
            id: Uuid::new_v4(),
        };
        let encoded = encode_cursor(cursor);
        let decoded = decode_cursor(&encoded).expect("decode");
        assert_eq!(decoded.id, cursor.id);
        assert_eq!(decoded.created_at.unix_timestamp(), cursor.created_at.unix_timestamp());
    }
}
