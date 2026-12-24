//! 零依赖 ZIP Store（不压缩）写入器：固定元数据、精确 CRC32、无需回写，可直接输出到管道。
use std::io::{self, Write};

fn crc32(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

fn limit() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "文件超出 ZIP32 写入范围")
}

pub(super) struct Archive<'a, W> {
    out: &'a mut W,
    directory: Vec<u8>,
    offset: u32,
    count: u16,
}

impl<'a, W: Write> Archive<'a, W> {
    pub fn new(out: &'a mut W) -> Self {
        Self {
            out,
            directory: Vec::new(),
            offset: 0,
            count: 0,
        }
    }

    pub fn add(&mut self, name: &str, contents: impl AsRef<[u8]>) -> io::Result<()> {
        if !name.is_ascii() || name.len() >= u16::MAX as usize {
            return Err(limit());
        }
        let data = contents.as_ref();
        let size = u32::try_from(data.len()).map_err(|_| limit())?;
        let next = self
            .offset
            .checked_add(30 + name.len() as u32)
            .and_then(|o| o.checked_add(size))
            .ok_or_else(limit)?;
        self.count = self.count.checked_add(1).ok_or_else(limit)?;
        let mut fields = [0u8; 26];
        fields[0..2].copy_from_slice(&20u16.to_le_bytes());
        let date: u16 = ((2026 - 1980) << 9) | (12 << 5) | 23;
        fields[8..10].copy_from_slice(&date.to_le_bytes());
        fields[10..14].copy_from_slice(&crc32(data).to_le_bytes());
        fields[14..18].copy_from_slice(&size.to_le_bytes());
        fields[18..22].copy_from_slice(&size.to_le_bytes());
        fields[22..24].copy_from_slice(&(name.len() as u16).to_le_bytes());

        self.out.write_all(b"PK\x03\x04")?;
        self.out.write_all(&fields)?;
        self.out.write_all(name.as_bytes())?;
        self.out.write_all(data)?;

        self.directory.extend_from_slice(b"PK\x01\x02\x14\x00");
        self.directory.extend_from_slice(&fields);
        self.directory.extend_from_slice(&[0; 10]);
        self.directory.extend_from_slice(&self.offset.to_le_bytes());
        self.directory.extend_from_slice(name.as_bytes());
        self.offset = next;
        Ok(())
    }

    pub fn finish(self) -> io::Result<()> {
        let size = u32::try_from(self.directory.len()).map_err(|_| limit())?;
        self.offset
            .checked_add(size)
            .and_then(|x| x.checked_add(22))
            .ok_or_else(limit)?;
        self.out.write_all(&self.directory)?;
        self.out.write_all(b"PK\x05\x06\0\0\0\0")?;
        self.out.write_all(&self.count.to_le_bytes())?;
        self.out.write_all(&self.count.to_le_bytes())?;
        self.out.write_all(&size.to_le_bytes())?;
        self.out.write_all(&self.offset.to_le_bytes())?;
        self.out.write_all(&[0; 2])
    }
}

#[cfg(test)]
mod tests {
    use super::{Archive, crc32};

    #[test]
    fn crc32_known_vectors() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b"abc"), 0x3524_41c2);
    }

    #[test]
    fn zip_store_layout_and_directory_offsets() {
        let mut a = Vec::new();
        {
            let mut zip = Archive::new(&mut a);
            zip.add("mimetype", "application/epub+zip").unwrap();
            zip.add("OEBPS/a.xhtml", b"<p>abc</p>").unwrap();
            zip.finish().unwrap();
        }
        assert_eq!(&a[0..4], b"PK\x03\x04");
        assert_eq!(u16::from_le_bytes([a[8], a[9]]), 0);
        assert_eq!(&a[30..38], b"mimetype");
        assert_eq!(&a[38..58], b"application/epub+zip");

        let mut pos = 0usize;
        let mut names = Vec::new();
        while &a[pos..pos + 4] == b"PK\x03\x04" {
            let size = u32::from_le_bytes(a[pos + 18..pos + 22].try_into().unwrap()) as usize;
            let name_len = u16::from_le_bytes(a[pos + 26..pos + 28].try_into().unwrap()) as usize;
            let extra_len = u16::from_le_bytes(a[pos + 28..pos + 30].try_into().unwrap()) as usize;
            assert_eq!(extra_len, 0);
            let name = std::str::from_utf8(&a[pos + 30..pos + 30 + name_len])
                .unwrap()
                .to_owned();
            let body_start = pos + 30 + name_len + extra_len;
            let crc_stored = u32::from_le_bytes(a[pos + 14..pos + 18].try_into().unwrap());
            assert_eq!(crc32(&a[body_start..body_start + size]), crc_stored);
            names.push(name);
            pos = body_start + size;
        }
        assert_eq!(names, ["mimetype", "OEBPS/a.xhtml"]);

        let eocd = a.len() - 22;
        assert_eq!(&a[eocd..eocd + 4], b"PK\x05\x06");
        assert_eq!(u16::from_le_bytes([a[eocd + 10], a[eocd + 11]]), 2);
        let cd_size = u32::from_le_bytes(a[eocd + 12..eocd + 16].try_into().unwrap()) as usize;
        let cd_offset = u32::from_le_bytes(a[eocd + 16..eocd + 20].try_into().unwrap()) as usize;
        assert_eq!(cd_offset, pos);
        assert_eq!(cd_offset + cd_size, eocd);
        assert_eq!(&a[cd_offset..cd_offset + 4], b"PK\x01\x02");
        assert_eq!(
            u32::from_le_bytes(a[cd_offset + 16..cd_offset + 20].try_into().unwrap()),
            crc32(b"application/epub+zip")
        );
    }
}
