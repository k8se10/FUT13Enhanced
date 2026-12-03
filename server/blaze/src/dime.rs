//! Files for FIFA 13's store engine, DIME, which FUT's store waits on
//! (re_notes/fut_client.md, "The store engine").
//!
//! DIME asks EA's Origin for every PC product listed in `dimecfg.xml`; with
//! no Origin store the query fails, the engine disconnects and the FUT store
//! never finishes loading. Given `DIME_FILES_PATH` the game downloads that
//! file from us instead. It gets the player's own copy with the PC product ids
//! blanked, so there is nothing to ask Origin for, and the version raised, as
//! the engine only replaces a loaded file with a newer one. Everything else,
//! including what each product unlocks, is unchanged.

const ARCHIVE: &str = "data7.big";

/// A file under the `DIME_FILES_PATH` URL.
pub fn file(name: &str) -> Result<String, String> {
    let local = name == "dimecfg.xml"
        || name == "storecfg.xml"
        || name.strip_prefix("storedesc-").and_then(|n| n.strip_suffix(".xml")).is_some_and(|locale| {
            locale.len() == 6 && locale.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
        });
    if !local {
        return Err(format!("{name} is not a store file the install provides"));
    }
    let path = crate::big::game_dir().join(ARCHIVE);
    let entry = format!("data/store/{name}");
    let bytes = crate::big::read(&path, &[&entry])?.remove(0);
    let text = String::from_utf8(bytes).map_err(|_| format!("{entry} is not UTF-8"))?;
    if name == "dimecfg.xml" { without_pc_offers(&text) } else { Ok(text) }
}

/// `text` between `<tag>` and `</tag>`, searching from `from`, as a range.
fn element(text: &str, tag: &str, from: usize) -> Option<std::ops::Range<usize>> {
    let open = format!("<{tag}>");
    let start = from + text[from..].find(&open)? + open.len();
    let end = start + text[start..].find(&format!("</{tag}>"))?;
    Some(start..end)
}

fn without_pc_offers(config: &str) -> Result<String, String> {
    let mut out = config.to_string();
    let version = element(&out, "fileVersion", 0).ok_or("dimecfg.xml has no fileVersion")?;
    let next: u32 = out[version.clone()].trim().parse::<u32>().map_err(|e| format!("fileVersion: {e}"))? + 1;
    out.replace_range(version, &next.to_string());

    // The games' own <pc> blocks come before <content> and hold no products.
    let mut at = out.find("<content>").ok_or("dimecfg.xml has no content")?;
    while let Some(pc) = element(&out, "pc", at) {
        match element(&out[..pc.end], "offerId", pc.start) {
            Some(id) => {
                let removed = id.len();
                out.replace_range(id, "");
                at = pc.end - removed;
            }
            None => at = pc.end,
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blanks_pc_products_only() {
        let xml = "<fileVersion>10</fileVersion><games><pc><storeId>1</storeId></pc></games><content>\
                   <pulc><xenon><offerId>aa</offerId></xenon><pc><offerId>OFB:1</offerId><itemId>OFB:1</itemId></pc></pulc>\
                   <pulc><pc><itemId>x</itemId></pc></pulc>\
                   <pulc><xenon><offerId>bb</offerId></xenon><pc><offerId>OFB:2</offerId></pc></pulc></content>";
        let out = without_pc_offers(xml).unwrap();
        assert!(out.starts_with("<fileVersion>11</fileVersion>"));
        assert!(!out.contains("<offerId>OFB"));
        assert_eq!(out.matches("<offerId></offerId>").count(), 2);
        for kept in ["<offerId>aa</offerId>", "<offerId>bb</offerId>", "<itemId>OFB:1</itemId>", "<storeId>1</storeId>"] {
            assert!(out.contains(kept), "{kept}");
        }
    }

    #[test]
    fn reads_the_installed_store_files() {
        if !crate::big::game_dir().join(ARCHIVE).exists() {
            return;
        }
        let config = file("dimecfg.xml").unwrap();
        assert!(config.contains("</dime>"));
        let content = &config[config.find("<content>").unwrap()..];
        let mut at = 0;
        let mut blanked = 0;
        while let Some(pc) = element(content, "pc", at) {
            if let Some(id) = element(&content[..pc.end], "offerId", pc.start) {
                assert!(id.is_empty());
                blanked += 1;
            }
            at = pc.end;
        }
        assert!(blanked > 0);
        assert!(file("storecfg.xml").unwrap().contains('<'));
        assert!(file("storedesc-eng_us.xml").unwrap().contains('<'));
        assert!(file("../secret").is_err());
    }
}
