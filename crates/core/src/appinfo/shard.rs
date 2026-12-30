use super::*;
use anyhow::ensure;
use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use tempfile::NamedTempFile;

const V42: u64 = 0x10756442a;
const HEADER: usize = 44;
pub(super) const BACKUP: &str = "GabeSharpie.v42.bak";

fn path(dir: &Path, index: u8) -> PathBuf {
    dir.join(format!("appinfo_{index:02x}.vdf"))
}

pub fn has_shards(dir: &Path) -> Result<bool> {
    for index in 0..=255 {
        if path(dir, index).try_exists()? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) struct Cache {
    files: BTreeMap<u8, Vec<u8>>,
    owners: HashMap<u32, u8>,
}

impl Cache {
    pub(super) fn load(dir: &Path) -> Result<(AppInfo, Self)> {
        let mut info = AppInfo::default();
        let mut cache = Self {
            files: BTreeMap::new(),
            owners: HashMap::new(),
        };
        for index in 0..=255 {
            let file = path(dir, index);
            if !file.try_exists()? {
                continue;
            }
            let bytes = fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
            let shard = Shard::parse(index, bytes)
                .with_context(|| format!("parsing {}", file.display()))?;
            for (id, entry) in shard.info.apps {
                ensure!(
                    cache.owners.insert(id, index).is_none(),
                    "duplicate AppID {id}"
                );
                info.apps.insert(id, entry);
            }
            cache.files.insert(index, shard.info.data);
        }
        ensure!(
            !cache.files.is_empty(),
            "no AppInfo shards in {}",
            dir.display()
        );
        Ok((info, cache))
    }

    pub(super) fn save(
        &mut self,
        dir: &Path,
        backup_path: &Path,
        apps: &HashMap<u32, AppEntry>,
        ids: &[u32],
    ) -> Result<()> {
        let mut groups = BTreeMap::<u8, HashSet<u32>>::new();
        for id in ids {
            let index = *self
                .owners
                .get(id)
                .context("missing AppInfo shard; reload Steam data")?;
            groups.entry(index).or_default().insert(*id);
        }
        let mut changes = Vec::new();
        for (index, ids) in groups {
            let before = self.files[&index].clone();
            let shard = Shard::parse(index, before.clone())?;
            if let Some(after) = shard.edit(index, apps, &ids)? {
                changes.push(Change {
                    index,
                    before,
                    after,
                });
            }
        }
        if changes.is_empty() {
            return Ok(());
        }
        commit(dir, &changes, Some(backup_path))?;
        for change in changes {
            self.files.insert(change.index, change.after);
        }
        Ok(())
    }
}

struct Record {
    id: u32,
    index_offset: usize,
    data: std::ops::Range<usize>,
}

struct Shard {
    info: AppInfo,
    records: Vec<Record>,
    strings: usize,
    data: usize,
}

impl Shard {
    fn parse(index: u8, bytes: Vec<u8>) -> Result<Self> {
        let mut info = AppInfo {
            data: bytes,
            ..Default::default()
        };
        info.version = info.read_u64()?;
        if info.version != V42 {
            return Err(AppInfoError::UnsupportedVersion(info.version).into());
        }
        ensure!(
            info.read_u32()? == u32::from(index) && info.read_u32()? == 256,
            "invalid shard number"
        );
        let count = info.read_u32()?;
        let strings = HEADER + info.read_u32()? as usize;
        let string_count = info.read_u32()?;
        let data = strings + info.read_u32()? as usize;
        let size = info.read_u32()? as usize;
        let index_crc = info.read_u32()?;
        let header_crc = info.read_u32()?;
        ensure!(data + size == info.data.len(), "invalid shard length");
        ensure!(
            crc32fast::hash(&info.data[..40]) == header_crc,
            "header CRC mismatch"
        );
        ensure!(
            crc32fast::hash(&info.data[HEADER..data]) == index_crc,
            "index CRC mismatch"
        );
        info.offset = strings;
        for _ in 0..string_count {
            ensure!(info.offset < data, "invalid string count");
            let key = info.read_string()?;
            info.string_pool.push(key);
        }
        ensure!(info.offset == data, "invalid string table length");

        let mut records = Vec::new();
        let mut cursor = HEADER;
        let mut next_data = data;
        for _ in 0..count {
            let index_offset = cursor;
            info.offset = cursor;
            let appid = info.read_u32()?;
            let start = data + info.read_u32()? as usize;
            let size = info.read_u32()?;
            let end = start + size as usize;
            let summary = info.read_u32()? as usize;
            cursor = info.offset + summary;
            ensure!(
                summary >= 37 && cursor <= strings,
                "invalid index for {appid}"
            );
            ensure!(
                start == next_data && size >= 20 && end <= info.data.len(),
                "invalid data range for {appid}"
            );
            next_data = end;
            let change_number = info.read_u32()?;
            let last_update = info.read_u32()?;
            let access_token = info.read_u64()?;
            let state = if info.read_byte()? == 0 { 2 } else { 1 };
            let checksum_text = info.read_20()?;
            info.offset = start;
            let hash = info.read_20()?;
            ensure!(
                checksum_binary(&info.data[info.offset..end]) == hash,
                "binary checksum mismatch for {appid}"
            );
            let sections = info
                .parse_subsections()
                .with_context(|| format!("reading AppID {appid}"))?;
            ensure!(info.offset == end, "incorrect VDF length for {appid}");
            let entry = AppEntry {
                appid,
                size,
                state,
                last_update,
                access_token,
                checksum_text,
                change_number,
                checksum_binary: hash,
                sections,
            };
            ensure!(
                info.apps.insert(appid, entry).is_none(),
                "duplicate AppID {appid}"
            );
            records.push(Record {
                id: appid,
                index_offset,
                data: start..end,
            });
        }
        ensure!(
            cursor == strings && next_data == info.data.len(),
            "unexpected trailing shard bytes"
        );
        Ok(Self {
            info,
            records,
            strings,
            data,
        })
    }

    fn edit(
        mut self,
        index: u8,
        apps: &HashMap<u32, AppEntry>,
        ids: &HashSet<u32>,
    ) -> Result<Option<Vec<u8>>> {
        let original = std::mem::take(&mut self.info.data);
        // The pooled encoder now appends only newly introduced keys to info.data.
        let mut out = original[..self.data].to_vec();
        let mut payload = Vec::new();
        let mut changed = false;
        for rec in self.records {
            let pos = rec.index_offset;
            let offset = payload.len();
            let old = &self.info.apps[&rec.id].sections;
            let new = &apps[&rec.id].sections;
            if ids.contains(&rec.id) && old != new {
                // Imports can replace entire trees. Do not silently invalidate Steam's derived summary.
                for key in [
                    "type",
                    "parent",
                    "exfgls",
                    "releasestate",
                    "releasestateoverride",
                    "releasestatesteamchina",
                    "releasestateoverrideinverse",
                    "releasestateoverridecountries",
                    "additionalcontentforapps",
                ] {
                    let section = if key == "additionalcontentforapps" {
                        "extended"
                    } else {
                        "common"
                    };
                    let field = ["appinfo", section, key];
                    ensure!(
                        lookup(old, &field) == lookup(new, &field),
                        "AppID {}: cannot change indexed field {key}",
                        rec.id
                    );
                }
                let bytes = self.info.encode_subsections(new)?;
                payload.extend(checksum_binary(&bytes));
                payload.extend(bytes);
                // Preserve Steam's PICS source hash and summary; the form edits only display metadata.
                changed = true;
            } else {
                payload.extend(&original[rec.data]);
            }
            put(&mut out, pos + 4, offset)?;
            put(&mut out, pos + 8, payload.len() - offset)?;
        }
        if !changed {
            return Ok(None);
        }
        out.extend(self.info.data);
        let string_size = out.len() - self.strings;
        put(&mut out, 24, self.info.string_pool.len())?;
        put(&mut out, 28, string_size)?;
        put(&mut out, 32, payload.len())?;
        let index_crc = crc32fast::hash(&out[HEADER..]);
        out[36..40].copy_from_slice(&index_crc.to_le_bytes());
        let header_crc = crc32fast::hash(&out[..40]);
        out[40..44].copy_from_slice(&header_crc.to_le_bytes());
        out.extend(payload);
        let checked = Self::parse(index, out)?;
        for id in ids {
            ensure!(
                checked.info.apps[id].sections == apps[id].sections,
                "round trip failed for {id}"
            );
        }
        Ok(Some(checked.info.data))
    }
}

fn lookup<'a>(mut node: &'a Node, path: &[&str]) -> Option<&'a Node> {
    for key in path {
        let Node::Dict(items) = node else { return None };
        node = &items.iter().find(|(k, _)| k.eq_ignore_ascii_case(key))?.1;
    }
    Some(node)
}

fn put(bytes: &mut [u8], offset: usize, value: usize) -> Result<()> {
    bytes[offset..offset + 4].copy_from_slice(&u32::try_from(value)?.to_le_bytes());
    Ok(())
}

struct Change {
    index: u8,
    before: Vec<u8>,
    after: Vec<u8>,
}

fn replace(file: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = NamedTempFile::new_in(file.parent().context("missing parent directory")?)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(file)
        .with_context(|| format!("replacing {}", file.display()))?;
    Ok(())
}

fn check_current(dir: &Path, change: &Change) -> Result<()> {
    let file = path(dir, change.index);
    ensure!(
        fs::read(&file)? == change.before,
        "{} changed; exit Steam and reload before saving",
        file.display()
    );
    Ok(())
}

fn commit(dir: &Path, changes: &[Change], backup_path: Option<&Path>) -> Result<()> {
    for change in changes {
        check_current(dir, change)?;
    }
    if let Some(file) = backup_path {
        // A single backup describes exactly one save, including the expected post-save files.
        let mut backup = b"GS42".to_vec();
        for change in changes {
            backup.push(change.index);
            backup.extend(checksum_binary(&change.after));
            backup.extend(u32::try_from(change.before.len())?.to_le_bytes());
            backup.extend(&change.before);
        }
        backup.extend(crc32fast::hash(&backup).to_le_bytes());
        replace(file, &backup)?;
    }
    for (i, change) in changes.iter().enumerate() {
        if let Err(error) = check_current(dir, change)
            .and_then(|_| replace(&path(dir, change.index), &change.after))
        {
            let mut failed = Vec::new();
            for prev in changes[..i].iter().rev() {
                let file = path(dir, prev.index);
                if fs::read(&file).ok().as_ref() != Some(&prev.after)
                    || replace(&file, &prev.before).is_err()
                {
                    failed.push(file);
                }
            }
            if !failed.is_empty() {
                bail!("{error}; failed to roll back {failed:?}");
            }
            return Err(error);
        }
    }
    Ok(())
}

pub(super) fn undo(dir: &Path, file: &Path) -> Result<()> {
    let bytes = fs::read(file).with_context(|| format!("reading {}", file.display()))?;
    ensure!(
        bytes.starts_with(b"GS42") && bytes.len() > 8,
        "invalid AppInfo backup"
    );
    let (content, crc) = bytes.split_at(bytes.len() - 4);
    ensure!(
        crc32fast::hash(content).to_le_bytes() == crc,
        "damaged AppInfo backup"
    );
    let mut input = &content[4..];
    let mut changes = Vec::new();
    let mut seen = HashSet::new();
    while !input.is_empty() {
        let (header, rest) = input
            .split_at_checked(25)
            .context("truncated backup header")?;
        let index = header[0];
        ensure!(seen.insert(index), "duplicate backup shard");
        let size = u32::from_le_bytes(header[21..].try_into()?) as usize;
        let (original, remaining) = rest
            .split_at_checked(size)
            .context("truncated backup shard")?;
        input = remaining;
        let before = fs::read(path(dir, index))?;
        if before == original {
            continue;
        }
        ensure!(
            checksum_binary(&before) == header[1..21],
            "shard {index:02x} changed since save; refusing to overwrite"
        );
        let after = Shard::parse(index, original.to_vec())?.info.data;
        changes.push(Change {
            index,
            before,
            after,
        });
    }
    commit(dir, &changes, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(index: u8) -> Vec<u8> {
        let mut vdf = vec![1, 0, 0, 0, 0, b'A', 0, 8];
        let mut bytes = Vec::new();
        for field in [
            V42 as u32,
            1,
            index.into(),
            256,
            1,
            80,
            1,
            5,
            28,
            0,
            0,
            100 + u32::from(index),
            0,
            28,
            64,
        ] {
            bytes.extend(field.to_le_bytes());
        }
        bytes.resize(HEADER + 80, 0);
        bytes.extend(b"name\0");
        let crc = crc32fast::hash(&bytes[HEADER..]);
        bytes[36..40].copy_from_slice(&crc.to_le_bytes());
        let crc = crc32fast::hash(&bytes[..40]);
        bytes[40..44].copy_from_slice(&crc.to_le_bytes());
        bytes.extend(checksum_binary(&vdf));
        bytes.append(&mut vdf);
        bytes
    }

    #[test]
    fn incremental_save_conflicts_and_undo() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        for i in 0..3 {
            fs::write(path(dir, i), fixture(i))?;
        }
        let backups = dir.join("backups");
        let mut service = AppInfoService::load(dir, &backups)?;
        for id in [100, 101] {
            service
                .appinfo
                .set_string_path(id, &["new"], "测试".into())?;
        }
        fs::write(path(dir, 1), b"external write")?;
        assert!(service.save_modified_apps(&[100, 101]).is_err());
        assert_eq!(fs::read(path(dir, 0))?, fixture(0));
        fs::write(path(dir, 1), fixture(1))?;
        service.save_modified_apps(&[100, 101])?;
        assert!(backups.join(BACKUP).is_file());
        assert!(!dir.join(BACKUP).exists());
        service.reload()?;
        assert_eq!(
            service.appinfo.get_string_path(101, &["new"]).as_deref(),
            Some("测试")
        );
        assert_eq!(fs::read(path(dir, 2))?, fixture(2));
        let saved = fs::read(path(dir, 1))?;
        fs::write(path(dir, 1), b"external write")?;
        assert!(service.undo_from_backup().is_err());
        assert_ne!(fs::read(path(dir, 0))?, fixture(0));
        fs::write(path(dir, 1), saved)?;
        service.undo_from_backup()?;
        for i in 0..3 {
            assert_eq!(fs::read(path(dir, i))?, fixture(i));
        }
        fs::rename(backups.join(BACKUP), dir.join(BACKUP))?;
        service.undo_from_backup()?;
        assert_eq!(fs::read(backups.join(BACKUP))?, fs::read(dir.join(BACKUP))?);
        Ok(())
    }

    #[test]
    fn rejects_corruption() {
        for offset in [16, 45, 125, 150] {
            let mut bytes = fixture(0);
            bytes[offset] ^= 1;
            assert!(Shard::parse(0, bytes).is_err());
        }
    }

    #[test]
    #[ignore = "requires local Steam v42 cache; edits only temporary copies"]
    fn local_steam_copy() -> Result<()> {
        let mut paths = crate::config::detect_paths()?;
        let tmp = tempfile::tempdir()?;
        for i in 0..=255 {
            let source = path(&paths.appinfo_path, i);
            if source.is_file() {
                fs::copy(source, path(tmp.path(), i))?;
            }
        }
        paths.appinfo_path = tmp.path().into();
        paths.backup_dir = tmp.path().join("backups");
        paths.modifications_path = tmp.path().join("modifications.json");
        let mut state = crate::state::AppState::new(paths)?;
        let originals = state.appinfo_service.shards.as_ref().unwrap().files.clone();
        println!(
            "{} shards, {} entries, {} rows",
            originals.len(),
            state.appinfo_service.appinfo.apps.len(),
            state.rows.len()
        );
        assert!(!state.rows.is_empty());
        let ids: Vec<_> = state.rows.iter().take(10).map(|row| row.id).collect();
        for &id in &ids {
            let mut form = state.form_for(id).unwrap();
            form.name = format!("测试 {id}");
            state.apply_form(&form)?;
        }
        state.save_all()?;
        state.reload()?;
        for id in ids {
            assert_eq!(state.form_for(id).unwrap().name, format!("测试 {id}"));
        }
        state.undo_from_backup()?;
        for (i, bytes) in originals {
            assert_eq!(fs::read(path(tmp.path(), i))?, bytes);
        }
        Ok(())
    }
}
